use super::spec::{EXIT, REDUCED, reduced};

#[derive(Default)]
pub struct GLeaving {
    pub running: bool,
    number: u64,
}

impl GLeaving {
    pub fn cancel(&mut self) {
        self.running = false;
        self.number += 1;
    }

    pub fn start<T: 'static>(
        &mut self,
        cx: &mut gpui::Context<T>,
        find: fn(&mut T) -> &mut GLeaving,
        done: impl FnOnce(&mut T, &mut gpui::Context<T>) + 'static,
    ) {
        if self.running {
            return;
        }
        self.running = true;
        self.number += 1;
        let number = self.number;
        let time = if reduced(cx) { REDUCED } else { EXIT };
        cx.notify();
        cx.spawn(async move |view, cx| {
            cx.background_executor().timer(time).await;
            view.update(cx, |view, cx| {
                let leaving = find(view);
                if leaving.running && leaving.number == number {
                    leaving.running = false;
                    done(view, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
