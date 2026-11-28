use std::rc::Rc;

use gpui::{App, Entity, IntoElement, RenderOnce, Window};
use i18n::t;
use ui::{Button, Field, Form, Input, Modal};

type Action = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Requests the verification code for an Apple Account sign-in.
#[derive(IntoElement)]
pub(crate) struct VerificationPrompt {
    input: Entity<Input>,
    submit: Option<Action>,
    cancel: Option<Action>,
}

impl VerificationPrompt {
    pub fn new(input: Entity<Input>) -> Self {
        Self {
            input,
            submit: None,
            cancel: None,
        }
    }

    pub fn on_submit(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.submit = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VerificationPrompt {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let submit = self.submit.clone();
        let cancel = self.cancel.clone();
        Modal::new("apple-verification", t!("login-apple-verification-title"))
            .detail(t!("login-apple-verification-detail"))
            .close_button()
            .child(
                Form::new("apple-verification-form")
                    .field(Field::new(&self.input, cx).label(t!("login-apple-verification-label")))
                    .on_submit(move |_, window, cx| {
                        if let Some(submit) = &submit {
                            submit(&(), window, cx);
                        }
                    })
                    .on_dismiss(move |_, window, cx| {
                        if let Some(cancel) = &cancel {
                            cancel(&(), window, cx);
                        }
                    }),
            )
            .action(
                Button::new("apple-verification-submit")
                    .primary()
                    .label(t!("login-server-submit"))
                    .on_click(move |_, window, cx| {
                        if let Some(submit) = &self.submit {
                            submit(&(), window, cx);
                        }
                    }),
            )
            .on_dismiss(move |_, window, cx| {
                if let Some(cancel) = &self.cancel {
                    cancel(&(), window, cx);
                }
            })
    }
}
