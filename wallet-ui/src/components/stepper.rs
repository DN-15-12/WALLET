//! Step indicator for multi-step flows (dots joined by lines).

use dioxus::prelude::*;

fn step_class(step: usize, current: usize) -> &'static str {
    if step < current {
        "step step-done"
    } else if step == current {
        "step step-active"
    } else {
        "step"
    }
}

/// Shows `total` steps and highlights `current` (zero based). Earlier steps are marked done.
#[component]
pub fn Stepper(total: usize, current: usize) -> Element {
    let label = format!("Langkah {} dari {}", current + 1, total);

    rsx! {
        div { class: "stepper", role: "img", "aria-label": "{label}",
            for step in 0..total {
                if step > 0 {
                    span {
                        key: "line-{step}",
                        class: if step <= current { "step-line step-line-done" } else { "step-line" },
                    }
                }
                span { key: "step-{step}", class: step_class(step, current) }
            }
        }
    }
}
