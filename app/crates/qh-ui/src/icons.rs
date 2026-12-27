//! Inline SVG icons. Stroke-based 24x24, inherits text color, no deps.

use leptos::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let inner = match name {
        // Mini version of the app mark: heart + pulse.
        "dashboard" => view! {
            <path d="M12 20C8.5 17 4 13.6 4 9.6 4 7 6 5.2 8.3 5.2c1.4 0 2.7.7 3.7 1.9 1-1.2 2.3-1.9 3.7-1.9C18 5.2 20 7 20 9.6c0 4-4.5 7.4-8 10.4z"/>
        }
        .into_any(),
        // Plate: outer rim + inner well.
        "food" => view! {
            <circle cx="12" cy="12" r="8.5"/>
            <circle cx="12" cy="12" r="4"/>
        }
        .into_any(),
        // Bathroom scale: body + needle arc.
        "weight" => view! {
            <rect x="4" y="4" width="16" height="16" rx="3"/>
            <path d="M8 8a4 4 0 0 1 8 0"/>
            <path d="M12 8v3"/>
        }
        .into_any(),
        // Pen-style injector: barrel + needle.
        "dose" => view! {
            <path d="M17 3l4 4-2 2-4-4z"/>
            <path d="M15 5L7 13l-3 8 8-3 8-8"/>
        }
        .into_any(),
        // Glass with a water line.
        "water" => view! {
            <path d="M6 3h12l-2 18H8L6 3z"/>
            <path d="M7.3 9h9.4"/>
        }
        .into_any(),
        // Medical cross in a circle: blood pressure, SpO2, the spot checks.
        "vitals" => view! {
            <circle cx="12" cy="12" r="9"/>
            <path d="M12 8v8M8 12h8"/>
        }
        .into_any(),
        // ECG pulse line.
        "pulse" => view! {
            <path d="M3 12h4l2.5-6 4 12 2.5-6h5"/>
        }
        .into_any(),
        // Air currents: SpO2.
        "o2" => view! {
            <path d="M3 8h9a3 3 0 1 0-3-3"/>
            <path d="M3 12h13a3 3 0 1 1-3 3"/>
        }
        .into_any(),
        // Capsule: rotated pill with a seam.
        "pills" => view! {
            <g transform="rotate(-45 12 12)">
                <rect x="4" y="9" width="16" height="6.5" rx="3.25"/>
                <path d="M12 9v6.5"/>
            </g>
        }
        .into_any(),
        // Droplet.
        "glucose" => view! {
            <path d="M12 3s6 6.6 6 11a6 6 0 0 1-12 0c0-4.4 6-11 6-11z"/>
        }
        .into_any(),
        // Stacked plates: saved meals and food groups.
        "meals" => view! {
            <path d="M4 8.5l8-4.2 8 4.2-8 4.2z"/>
            <path d="M4 13.5l8 4.2 8-4.2"/>
        }
        .into_any(),
        // Walking figure: exercise.
        "exercise" => view! {
            <circle cx="13.5" cy="4.2" r="1.8"/>
            <path d="M13 7l-3.2 4 2 3.2-1.3 6.8"/>
            <path d="M9.8 11l-3 2.2"/>
            <path d="M11.8 14.2l4 2 2.3 5.3"/>
            <path d="M13 7l3 1.5 2.5 3"/>
        }
        .into_any(),
        // Page with lines: reports and exports.
        "reports" => view! {
            <path d="M7 3h7l4 4v14H7z"/>
            <path d="M14 3v4h4"/>
            <path d="M10 12h5M10 16h5"/>
        }
        .into_any(),
        // Bar marks.
        "charts" => view! {
            <path d="M5 20V10"/>
            <path d="M12 20V4"/>
            <path d="M19 20v-7"/>
        }
        .into_any(),
        // Question mark.
        "help" => view! {
            <circle cx="12" cy="12" r="9"/>
            <path d="M9.5 9.2a2.5 2.5 0 1 1 3.4 2.3c-.8.4-.9 1-.9 1.7"/>
            <circle cx="12" cy="16.8" r="0.5" fill="currentColor"/>
        }
        .into_any(),
        // Sliders.
        "settings" => view! {
            <path d="M4 8h8M18 8h2"/>
            <circle cx="15" cy="8" r="2"/>
            <path d="M4 16h4M12 16h8"/>
            <circle cx="9" cy="16" r="2"/>
        }
        .into_any(),
        _ => view! { <circle cx="12" cy="12" r="6"/> }.into_any(),
    };
    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {inner}
        </svg>
    }
}

/// The app mark, inline so the header needs no asset fetch.
#[component]
pub fn LogoMark() -> impl IntoView {
    view! {
        <svg class="logo" viewBox="0 0 128 128" aria-hidden="true">
            <rect width="128" height="128" rx="26" fill="#1e2b22"/>
            <path d="M64 102C52 94.7 32 80.6 32 59.5 32 46.6 41.8 38 52.6 38c5.1 0 9.3 2.3 11.4 6.1C66.1 40.3 70.3 38 75.4 38 86.2 38 96 46.6 96 59.5c0 21.1-20 35.2-32 42.5z"
                fill="#4fae6b"/>
            <path d="M38 66h12l5.5-11 8 22 5.5-11h21"
                fill="none" stroke="#0f1712" stroke-width="5.5"
                stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
    }
}
