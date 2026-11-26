//! One rendering notifier per window, shared by whoever needs frames (fps counter, bounds overlay).
use slint::{GraphicsAPI, RenderingState};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type Hook = Box<dyn FnMut(RenderingState, &GraphicsAPI)>;
type Hooks = Rc<RefCell<Vec<Hook>>>;

thread_local! {
    // keyed by the window's address: a slint::Window lives as long as its component
    static HOOKS: RefCell<HashMap<usize, Hooks>> = RefCell::new(HashMap::new());
}

/// Call `f` around every frame of `window` (in the order hooks were added).
pub fn on_render(window: &slint::Window, f: impl FnMut(RenderingState, &GraphicsAPI) + 'static) {
    let key = window as *const _ as usize;
    let (hooks, fresh) = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let fresh = !h.contains_key(&key);
        (h.entry(key).or_default().clone(), fresh)
    });
    hooks.borrow_mut().push(Box::new(f));
    if fresh {
        let hooks = hooks.clone();
        if let Err(e) = window.set_rendering_notifier(move |state, api| {
            for h in hooks.borrow_mut().iter_mut() {
                h(state.clone(), api);
            }
        }) {
            eprintln!("taunix-devtools: no rendering notifier: {e:?}");
        }
    }
}
