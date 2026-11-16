//! Small main-thread WebKit host. Native settings follow the recovered
//! CustomWidgetWebView initializer (7.2.41: 0x10000a854); see MECHANICS.md.
use objc2::{
    msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
    MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{NSBackingStoreType, NSColor, NSView, NSWindow, NSWindowStyleMask};
use objc2_foundation::{ns_string, NSPoint, NSRect, NSSize, NSString, NSURL};

// Share the settings verified against the current original, rather than keep
// duplicate literals in the native host. See main-preview-deep20261111/*.c.
use super::{USER_SCRIPT_INJECTION_TIME, USER_SCRIPT_MAIN_FRAME_ONLY,
    WEBVIEW_AUTORESIZING_MASK, URL_REQUEST_CACHE_POLICY, URL_REQUEST_TIMEOUT_SECONDS};

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

pub struct Window {
    window: Retained<NSWindow>,
    web: Retained<AnyObject>,
}

impl Window {
    pub fn open(url: &str, zoom: f64) -> Result<Self, String> {
        let mtm = MainThreadMarker::new().ok_or("Native preview must open on the main thread.")?;
        let url = NSURL::URLWithString(&NSString::from_str(url)).ok_or("Invalid preview URL.")?;
        // WebKit objects are all allocated, used and dropped on eframe's main
        // thread. The dynamic calls below use the SDK's Objective-C signatures.
        unsafe {
            let configuration = new_object(c"WKWebViewConfiguration")?;
            let controller: Retained<AnyObject> = msg_send![&configuration, userContentController];
            let script_class = AnyClass::get(c"WKUserScript").ok_or("WebKit is unavailable.")?;
            let allocated: Allocated<AnyObject> = msg_send![script_class, alloc];
            let source = ns_string!("window.__flowcraftPreview = true; window.addEventListener('flutter-first-frame', function () { document.documentElement.dataset.flowcraftReady = 'true'; });");
            let script: Retained<AnyObject> = msg_send![allocated, initWithSource: source, injectionTime: USER_SCRIPT_INJECTION_TIME, forMainFrameOnly: USER_SCRIPT_MAIN_FRAME_ONLY];
            let _: () = msg_send![&controller, addUserScript: &*script];
            let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(430.0, 820.0));
            let web_class = AnyClass::get(c"WKWebView").ok_or("WebKit is unavailable.")?;
            let allocated: Allocated<AnyObject> = msg_send![web_class, alloc];
            let web: Retained<AnyObject> =
                msg_send![allocated, initWithFrame: rect, configuration: &*configuration];
            let number_class = AnyClass::get(c"NSNumber").unwrap();
            let no: Retained<AnyObject> = msg_send![number_class, numberWithBool: false];
            let _: () = msg_send![&web, setValue: &*no, forKey: ns_string!("drawsBackground")];
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect,
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window.setTitle(ns_string!("Dart Preview — FlowCraft Studio"));
            window.setOpaque(false);
            window.setBackgroundColor(Some(&NSColor::clearColor()));
            // Original 0x10000aa44..0x10000ac50 backs both views with clear,
            // nonopaque layers, then sizes the web view to its host bounds.
            let host = NSView::initWithFrame(NSView::alloc(mtm), rect);
            let view = &*((&*web as *const AnyObject).cast::<NSView>());
            make_layer_transparent(&host);
            make_layer_transparent(view);
            view.setFrame(host.bounds());
            let _: () = msg_send![&web, setAutoresizingMask: WEBVIEW_AUTORESIZING_MASK];
            host.addSubview(view);
            window.setContentView(Some(&host));
            let result = Self { window, web };
            if zoom != super::DEFAULT_PAGE_ZOOM {
                result.set_zoom(zoom);
            }
            let request_class = AnyClass::get(c"NSURLRequest").unwrap();
            let request: Retained<AnyObject> = msg_send![request_class, requestWithURL: &*url, cachePolicy: URL_REQUEST_CACHE_POLICY, timeoutInterval: URL_REQUEST_TIMEOUT_SECONDS];
            let _: Option<Retained<AnyObject>> = msg_send![&result.web, loadRequest: &*request];
            result.window.center();
            result.window.makeKeyAndOrderFront(None);
            Ok(result)
        }
    }

    pub fn set_zoom(&self, zoom: f64) {
        let zoom = super::renderer_page_zoom(zoom);
        unsafe {
            let _: () = msg_send![&self.web, setPageZoom: zoom];
        }
    }
}

fn make_layer_transparent(view: &NSView) {
    view.setWantsLayer(true);
    unsafe {
        let layer: Option<Retained<AnyObject>> = msg_send![view, layer];
        if let Some(layer) = layer {
            let _: () = msg_send![&layer, setOpaque: false];
            // Preserve CGColor's Objective-C encoding and ownership.
            let color = NSColor::clearColor().CGColor();
            let _: () = msg_send![&layer, setBackgroundColor: &*color];
        }
    }
}

unsafe fn new_object(name: &std::ffi::CStr) -> Result<Retained<AnyObject>, String> {
    let class = AnyClass::get(name).ok_or("WebKit is unavailable.")?;
    Ok(unsafe { msg_send![class, new] })
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _: () = msg_send![&self.web, stopLoading];
        }
        self.window.close();
    }
}
