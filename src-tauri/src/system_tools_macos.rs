//! macOS gir alle tekstfelt sine egne verktøy: skriveverktøy (KI: «Proofread», «Rewrite») i
//! Rediger-menyen og i et ikon ved markert tekst, og «Look Up» (⌃⌘D, trykk med tre fingre) med
//! forslag fra nettet. I eksamensmodus skal de ikke virke (#217, docs/udir-krav.md). Klassen til
//! webviewen får egne metoder som følger eksamensmodus, og ikonet, som WebKit viser utenom dem,
//! stoppes i Apples `WTWritingTools`. Apples innstillinger `writingToolsBehavior` og
//! `allowsWritingToolsAffordance` holder ikke: menypunktene og ikonet virker uansett (prøvd på
//! macOS 27).

use std::ffi::CStr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{ClassType, ffi, msg_send, sel};
use objc2_foundation::{NSBundle, NSRect, ns_string};
use objc2_web_kit::WKWebView;

static STOPPED: AtomicBool = AtomicBool::new(false);

/// Slå systemets verktøy av (eller på igjen) i webviewen med metodene fra [`install`].
pub(crate) fn stop(stopped: bool) {
    STOPPED.store(stopped, Ordering::SeqCst);
    if stopped && !guard_icon() {
        eprintln!("Kunne ikke stoppe ikonet for skriveverktøy i macOS under eksamen");
    }
}

/// `-[WTWritingTools scheduleShowAffordanceForSelectionRect:ofView:forDelegate:]`.
type ShowIcon = extern "C-unwind" fn(&AnyObject, Sel, NSRect, *mut AnyObject, *mut AnyObject);

/// Apples egen metode, satt av [`guard_icon`].
static SHOW_ICON: OnceLock<ShowIcon> = OnceLock::new();

/// Ikonet ved markert tekst. Et klikk på det åpner hele panelet uten å gå via webviewen.
extern "C-unwind" fn show_icon(
    this: &AnyObject,
    name: Sel,
    selection: NSRect,
    view: *mut AnyObject,
    delegate: *mut AnyObject,
) {
    if !STOPPED.load(Ordering::SeqCst)
        && let Some(system) = SHOW_ICON.get()
    {
        system(this, name, selection, view, delegate);
    }
}

/// Sett [`show_icon`] foran Apples metode, én gang. WebKit laster rammeverket først når det trengs,
/// så det lastes her. `true` også når macOS ikke har skriveverktøy.
fn guard_icon() -> bool {
    static GUARDED: OnceLock<bool> = OnceLock::new();
    *GUARDED.get_or_init(|| {
        let path = ns_string!("/System/Library/PrivateFrameworks/WritingToolsUI.framework");
        let Some(framework) = NSBundle::bundleWithPath(path) else {
            return true;
        };
        // SAFETY: rammeverket er Apples eget og lastes av WebKit også.
        unsafe { framework.load() };
        let Some(method) = AnyClass::get(c"WTWritingTools").and_then(|class| {
            class.instance_method(sel!(scheduleShowAffordanceForSelectionRect:ofView:forDelegate:))
        }) else {
            return false;
        };
        // SAFETY: signaturen er den metoden har (`v@:{CGRect}@@`), og Apples metode lagres før
        // vår tar over, så `show_icon` alltid har den.
        unsafe {
            let system = std::mem::transmute::<Imp, ShowIcon>(method.implementation());
            let _ = SHOW_ICON.set(system);
            method.set_implementation(std::mem::transmute::<ShowIcon, Imp>(show_icon));
        }
        true
    })
}

/// «Look Up».
extern "C-unwind" fn look_up(this: &AnyObject, _: Sel, event: *mut AnyObject) {
    if !STOPPED.load(Ordering::SeqCst) {
        // SAFETY: `NSResponder` har metoden.
        unsafe { msg_send![super(this, WKWebView::class()), quickLookWithEvent: event] }
    }
}

/// Handlingen fra menypunktene.
extern "C-unwind" fn show(this: &AnyObject, _: Sel, sender: *mut AnyObject) {
    if !STOPPED.load(Ordering::SeqCst) {
        // SAFETY: `install` krever at `WKWebView` har metoden.
        unsafe { msg_send![super(this, WKWebView::class()), showWritingTools: sender] }
    }
}

/// Er menypunktet på? Grått når skriveverktøyene er av.
extern "C-unwind" fn validate(this: &AnyObject, _: Sel, item: *mut AnyObject) -> Bool {
    // SAFETY: AppKit gir et `NSValidatedUserInterfaceItem`, som har `action`; `WKWebView` har metoden.
    unsafe {
        let action: Option<Sel> = msg_send![item, action];
        if STOPPED.load(Ordering::SeqCst) && action == Some(sel!(showWritingTools:)) {
            return Bool::NO;
        }
        msg_send![super(this, WKWebView::class()), validateUserInterfaceItem: item]
    }
}

/// Gi klassen til `webview` metodene. `false` hvis den ikke er en underklasse av `WKWebView`, eller
/// har dem fra før.
pub(crate) fn install(webview: &AnyObject) -> bool {
    // wrys egen underklasse; KVO kan ha lagt en til under den.
    std::iter::successors(Some(webview.class()), |class| class.superclass())
        .find(|class| class.superclass() == Some(WKWebView::class()))
        .is_some_and(|class| follow_exam(class, WKWebView::class()))
}

/// `system`: klassen metodene går videre til. Eldre macOS har ingen skriveverktøy, og metodene
/// `system` ikke har, legges ikke til.
fn follow_exam(class: &AnyClass, system: &AnyClass) -> bool {
    /// `BOOL` i en signatur er `signed char` på Intel.
    const INTEL: bool = cfg!(target_arch = "x86_64");
    /// `BOOL (id, SEL, id)`.
    const VALIDATE: &CStr = if INTEL { c"c@:@" } else { c"B@:@" };
    /// `void (id, SEL, id)`.
    const ACT: &CStr = c"v@:@";
    type Validate = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> Bool;
    type Act = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject);
    // SAFETY: Objective-C kaller metodene med signaturene over, som er dem funksjonene har; `Imp` er
    // bare typen kjøretiden lagrer alle metoder som.
    let methods = unsafe {
        [
            (sel!(showWritingTools:), std::mem::transmute::<Act, Imp>(show), ACT),
            (sel!(quickLookWithEvent:), std::mem::transmute::<Act, Imp>(look_up), ACT),
            (
                sel!(validateUserInterfaceItem:),
                std::mem::transmute::<Validate, Imp>(validate),
                VALIDATE,
            ),
        ]
    };
    let class = std::ptr::from_ref(class).cast_mut();
    methods.into_iter().filter(|(name, ..)| system.instance_method(*name).is_some()).all(
        |(name, method, types)| {
            // SAFETY: klassen er registrert, og `types` beskriver `method`.
            unsafe { ffi::class_addMethod(class, name, method, types.as_ptr()) }.as_bool()
        },
    )
}

#[cfg(test)]
mod tests {
    use objc2::rc::Retained;
    use objc2::runtime::ClassBuilder;

    use super::*;

    /// Prøves på egne klasser, uten webview. Når de er stoppet, spørres ikke `WKWebView`.
    #[test]
    fn the_system_tools_are_refused_during_an_exam() {
        extern "C-unwind" fn action(_: &AnyObject, _: Sel) -> Sel {
            sel!(showWritingTools:)
        }
        let class = |name| {
            ClassBuilder::new(name, objc2::class!(NSObject)).expect("klassen finnes ikke fra før")
        };
        let view = class(c"SetikaWritingToolsTest").register();
        assert!(follow_exam(view, WKWebView::class()));
        assert!(!follow_exam(view, WKWebView::class()), "metodene legges bare til én gang");
        let mut item = class(c"SetikaWritingToolsItem");
        // SAFETY: signaturen er den funksjonen har.
        unsafe { item.add_method(sel!(action), action as extern "C-unwind" fn(_, _) -> _) };
        let item = item.register();
        stop(true);
        assert!(guard_icon(), "Apple har endret metoden som viser ikonet");
        // SAFETY: klassene arver NSObject, så `new` gir eide objekter, og metodene er lagt til over.
        unsafe {
            let view: Retained<AnyObject> = msg_send![view, new];
            let item: Retained<AnyObject> = msg_send![item, new];
            let allowed: bool = msg_send![&*view, validateUserInterfaceItem: &*item];
            assert!(!allowed);
            // Eldre macOS har den ikke.
            if WKWebView::class().instance_method(sel!(showWritingTools:)).is_some() {
                let _: () = msg_send![&*view, showWritingTools: &*item];
            }
            let _: () = msg_send![&*view, quickLookWithEvent: &*item];
        }
    }
}
