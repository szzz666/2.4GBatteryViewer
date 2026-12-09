//! 任务栏形态：把无边框置顶窗口停靠在任务栏右侧的空白处。
//!
//! 历史：最早用 SetParent 把窗口塞进 ReBarWindow32 当真正的子窗口，
//! 但 Explorer 重启会连带销毁它，而 Tauri 不允许用同一个 label 重建 webview，
//! 结果药丸永久消失。现在改为顶层置顶窗口 + 屏幕坐标停靠：
//! 不属于 Explorer 窗口树，Explorer 怎么重启都不影响，位置由看门狗持续校正。
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};

use tauri::{AppHandle, Manager};

use crate::model::AppSettings;
use crate::winapi as w;

/// 最近一次停靠时任务栏窗口的句柄（只用于健康检查）
static DOCKED_ON: AtomicIsize = AtomicIsize::new(0);

/// 前端心跳（毫秒时间戳）：药丸的 WebView 活着时每 4 秒写一次。
/// 超过 20 秒没心跳说明页面卡死 / 白屏，看门狗会重载它。
static LAST_BEAT: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 前端心跳
pub fn note_heartbeat() {
    LAST_BEAT.store(now_ms(), Ordering::Relaxed);
}

/// 启动时清零，避免上一进程的时间戳误判
pub fn reset_heartbeat() {
    LAST_BEAT.store(now_ms(), Ordering::Relaxed);
}

pub fn is_embedded() -> bool {
    DOCKED_ON.load(Ordering::SeqCst) != 0
}

/// 计算药丸在屏幕上的矩形：贴任务栏右侧、垂直居中于任务栏
fn dock_rect(width: i32) -> (i32, i32, i32, i32) {
    let width = width.max(120);
    let shell = w::taskbar_hwnd();
    let sr = w::window_rect(shell);
    if sr.right <= sr.left || sr.bottom <= sr.top {
        // 任务栏暂时不可用（Explorer 正在重启）—— 先放到屏幕底部右侧
        let sw = unsafe { w::GetSystemMetrics(w::SM_CXSCREEN) };
        let sh = unsafe { w::GetSystemMetrics(w::SM_CYSCREEN) };
        let x = (if sw > 0 { sw } else { 1920 } - width - 320).max(0);
        let y = (if sh > 0 { sh } else { 1080 } - 44).max(0);
        return (x, y, width, 32);
    }
    let bar_h = sr.bottom - sr.top;
    let h = (bar_h - 10).clamp(20, 40);

    let tray = unsafe { w::FindWindowExW(shell, 0, w::wide("TrayNotifyWnd").as_ptr(), std::ptr::null()) };
    let tr = w::window_rect(tray);
    let right_edge = if tr.left > sr.left && tr.left < sr.right {
        tr.left
    } else {
        sr.right - 260
    };
    // 无背景，只显示内容：贴到托盘边上，只留 3px 呼吸感
    let x = (right_edge - width - 3).max(sr.left);
    let y = sr.top + (bar_h - h) / 2;
    (x, y, width, h)
}

/// 把药丸“挂”到任务栏窗口名下（GWLP_HWNDPARENT = owner，不是 SetParent 子窗口）。
///
/// 被拥有的顶层窗口永远绘制在 owner 之上，Explorer 点击任务栏 / 展开收起托盘溢出菜单
/// 时把任务栏抬到最顶层，也盖不住药丸，从而彻底消除那一下闪烁。
/// owner 被销毁（Explorer 重启）时药丸会被一起销毁，届时由看门狗重建。
fn ensure_owner(hwnd: isize) -> bool {
    let shell = unsafe { w::taskbar_hwnd() };
    if shell == 0 || shell == hwnd {
        return false;
    }
    let current = unsafe { w::GetWindowLongPtrW(hwnd, w::GWLP_HWNDPARENT) };
    if current != shell {
        unsafe { w::SetWindowLongPtrW(hwnd, w::GWLP_HWNDPARENT, shell) };
    }
    true
}

/// 把窗口停靠到任务栏右侧
pub fn dock(app: &AppHandle, width: i32) {
    let Some(win) = app.get_webview_window("taskbar") else {
        return;
    };
    if !win.is_visible().unwrap_or(false) {
        // 药丸被关掉（隐藏）时不要擅自 show 出来
        return;
    }
    let Ok(h) = win.hwnd() else { return };
    let hwnd = h.0 as isize;
    if hwnd == 0 || unsafe { w::IsWindow(hwnd) } == 0 {
        return;
    }
    let (x, y, cx, cy) = dock_rect(width);
    unsafe {
        w::SetWindowPos(
            hwnd,
            w::HWND_TOPMOST,
            x,
            y,
            cx,
            cy,
            w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW,
        );
    }
    let _ = win.show();
}

/// 停靠（保持"置顶、不抢焦点"的窗口样式）
pub fn embed(app: &AppHandle, engine: &std::sync::Arc<crate::engine::Engine>) -> Result<(), String> {
    LAST_BEAT.store(now_ms(), Ordering::Relaxed);
    let Some(win) = app.get_webview_window("taskbar") else {
        return Err("任务栏窗口未创建".into());
    };
    let hwnd = match win.hwnd() {
        Ok(h) if !h.0.is_null() => h.0 as isize,
        _ => return Err("窗口句柄尚未就绪".into()),
    };
    if unsafe { w::IsWindow(hwnd) } == 0 {
        return Err("窗口句柄已失效".into());
    }

    let width = engine.shared.settings.read().taskbar_width.max(140);
    let (x, y, cx, cy) = dock_rect(width);

    unsafe {
        // 顶层置顶窗口：不 SetParent，避免随 Explorer 一起被销毁
        let style = w::GetWindowLongPtrW(hwnd, w::GWL_STYLE);
        w::SetWindowLongPtrW(hwnd, w::GWL_STYLE, (style | w::WS_POPUP) & !w::WS_CHILD);
        let ex = w::GetWindowLongPtrW(hwnd, w::GWL_EXSTYLE);
        w::SetWindowLongPtrW(
            hwnd,
            w::GWL_EXSTYLE,
            (ex | w::WS_EX_TOOLWINDOW | w::WS_EX_NOACTIVATE) & !w::WS_EX_APPWINDOW,
        );
        w::SetWindowPos(
            hwnd,
            w::HWND_TOPMOST,
            x,
            y,
            cx,
            cy,
            w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW,
        );
    }
    ensure_owner(hwnd);
    DOCKED_ON.store(unsafe { w::taskbar_hwnd() }, Ordering::SeqCst);
    let _ = win.show();
    Ok(())
}

/// 解除停靠：隐藏并把标记清掉
pub fn unembed(app: &AppHandle) -> Result<(), String> {
    let Some(win) = app.get_webview_window("taskbar") else {
        return Ok(());
    };
    if let Ok(h) = win.hwnd() {
        let hwnd = h.0 as isize;
        if hwnd != 0 && unsafe { w::IsWindow(hwnd) } != 0 {
            unsafe {
                let ex = w::GetWindowLongPtrW(hwnd, w::GWL_EXSTYLE);
                w::SetWindowLongPtrW(hwnd, w::GWL_EXSTYLE, ex & !w::WS_EX_NOACTIVATE);
            }
        }
    }
    DOCKED_ON.store(0, Ordering::SeqCst);
    let _ = win.hide();
    Ok(())
}

/// 设置变化后重新摆位（顶层窗口用屏幕坐标，之前误用了子窗口的相对坐标，
/// 结果药丸被挪到屏幕左上角，看着就像"任务栏显示功能坏了"）
pub fn relayout(app: &AppHandle, settings: &AppSettings) {
    if !is_embedded() {
        return;
    }
    let parent = DOCKED_ON.load(Ordering::SeqCst);
    if parent == 0 || unsafe { w::IsWindow(parent) } == 0 {
        // 任务栏换了（Explorer 重启），交给 ensure_embedded 重新停靠
        return;
    }
    dock(app, settings.taskbar_width.max(140));
}

/// 看门狗：任务栏位置/尺寸变化或窗口被移动后重新贴回去
pub fn ensure_embedded(app: &AppHandle, engine: &std::sync::Arc<crate::engine::Engine>) {
    if !engine.shared.settings.read().taskbar_enabled {
        return;
    }
    // 句柄有效就不用进 Tauri 的窗口管理器查表，省一次加锁
    let Some(win) = app.get_webview_window("taskbar") else {
        let _ = crate::windows::ensure_taskbar_window(app, engine);
        return;
    };
    let hwnd = match win.hwnd() {
        Ok(h) if !h.0.is_null() => h.0 as isize,
        _ => {
            let _ = crate::windows::ensure_taskbar_window(app, engine);
            return;
        }
    };
    if unsafe { w::IsWindow(hwnd) } == 0 {
        // owner 被销毁（Explorer 重启）时药丸会跟着被系统销毁，这里重建它
        let _ = crate::windows::ensure_taskbar_window(app, engine);
        return;
    }
    ensure_owner(hwnd);

    let settings = engine.shared.settings.read().clone();
    let (x, y, cx, cy) = dock_rect(settings.taskbar_width.max(140));
    let r = w::window_rect(hwnd);
    let drift = (r.left - x).abs() + (r.top - y).abs() + (r.right - r.left - cx).abs();
    let visible = win.is_visible().unwrap_or(false);
    if drift > 6 || !visible {
        unsafe {
            w::SetWindowPos(
                hwnd,
                w::HWND_TOPMOST,
                x,
                y,
                cx,
                cy,
                w::SWP_NOACTIVATE | w::SWP_SHOWWINDOW,
            );
        }
        let _ = win.show();
    } else if w::is_covered(hwnd) {
        // 位置没变但被压住了：点托盘溢出箭头 / 弹出托盘气泡时，Explorer 会把任务栏
        // 抬到最顶层，药丸那一瞬间就从屏幕上消失。检测到被覆盖就立刻抬回最顶层；
        // 看门狗 150ms 一轮，肉眼基本看不到闪烁。
        unsafe {
            w::SetWindowPos(
                hwnd,
                w::HWND_TOPMOST,
                0,
                0,
                0,
                0,
                w::SWP_NOMOVE | w::SWP_NOSIZE | w::SWP_NOACTIVATE,
            );
        }
    }
    DOCKED_ON.store(unsafe { w::taskbar_hwnd() }, Ordering::SeqCst);

    // 白屏 / 卡死保护：药丸是透明窗口，WebView2 一旦停止绘制，整条药丸就等于消失。
    // 前端每 4 秒写一次心跳，20 秒没动静就重载页面（最多每 20 秒重载一次）。
    let beat = LAST_BEAT.load(Ordering::Relaxed);
    if beat != 0 && visible {
        let now = now_ms();
        if now > beat && now - beat > 20_000 {
            LAST_BEAT.store(now, Ordering::Relaxed);
            let _ = win.eval("window.location.reload()");
        }
    }
}

// ---------- 前台切换钩子：点击任务栏时"瞬间"抬回药丸 ----------

static HOOK_APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();
static HOOK_ENGINE: std::sync::OnceLock<std::sync::Arc<crate::engine::Engine>> =
    std::sync::OnceLock::new();

/// 药丸被压住时把它抬回最顶层
fn raise_pill(app: &AppHandle, engine: &std::sync::Arc<crate::engine::Engine>) {
    if !engine.shared.settings.read().taskbar_enabled {
        return;
    }
    let Some(win) = app.get_webview_window("taskbar") else {
        return;
    };
    let Ok(h) = win.hwnd() else { return };
    let hwnd = h.0 as isize;
    if hwnd == 0 || unsafe { w::IsWindow(hwnd) } == 0 {
        return;
    }
    if unsafe { w::is_covered(hwnd) } {
        unsafe {
            w::SetWindowPos(
                hwnd,
                w::HWND_TOPMOST,
                0,
                0,
                0,
                0,
                w::SWP_NOMOVE | w::SWP_NOSIZE | w::SWP_NOACTIVATE,
            );
        }
    }
}

unsafe extern "system" fn on_foreground(
    _hook: isize,
    event: u32,
    _hwnd: isize,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if event != w::EVENT_SYSTEM_FOREGROUND {
        return;
    }
    let (Some(app), Some(engine)) = (HOOK_APP.get(), HOOK_ENGINE.get()) else {
        return;
    };
    if !engine.shared.settings.read().taskbar_enabled {
        return;
    }
    let Some(win) = app.get_webview_window("taskbar") else {
        return;
    };
    let Ok(h) = win.hwnd() else { return };
    let hwnd = h.0 as isize;
    if hwnd == 0 || unsafe { w::IsWindow(hwnd) } == 0 {
        return;
    }
    // 前台切到任务栏时先立刻抬一次；Explorer 有时会晚几毫秒才把任务栏抬起来，
    // 再补几次短延时重试（总共约 70ms），避免出现"闪一下"。
    raise_pill(app, engine);
    let app2 = app.clone();
    let engine2 = std::sync::Arc::clone(engine);
    let _ = std::thread::Builder::new()
        .name("taskbar-raise-burst".into())
        .spawn(move || {
            for ms in [12u64, 28, 48, 70] {
                std::thread::sleep(std::time::Duration::from_millis(ms));
                raise_pill(&app2, &engine2);
            }
        });
}

/// 装前台切换钩子（需要自己的消息循环，所以单独起一个线程）
pub fn install_foreground_hook(app: AppHandle, engine: std::sync::Arc<crate::engine::Engine>) {
    let _ = HOOK_APP.set(app);
    let _ = HOOK_ENGINE.set(engine);
    let _ = std::thread::Builder::new()
        .name("taskbar-raise-hook".into())
        .spawn(|| unsafe {
            let hook = w::SetWinEventHook(
                w::EVENT_SYSTEM_FOREGROUND,
                w::EVENT_SYSTEM_FOREGROUND,
                0,
                Some(on_foreground),
                0,
                0,
                w::WINEVENT_OUTOFCONTEXT | w::WINEVENT_SKIPOWNPROCESS,
            );
            if hook == 0 {
                return;
            }
            let mut msg = w::MSG::default();
            while w::GetMessageW(&mut msg, 0, 0, 0) > 0 {
                w::TranslateMessage(&msg);
                w::DispatchMessageW(&msg);
            }
            w::UnhookWinEvent(hook);
        });
}
