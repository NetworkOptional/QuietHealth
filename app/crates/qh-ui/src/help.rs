use leptos::prelude::*;

#[component]
pub fn HelpPanel() -> impl IntoView {
    view! {
        <section class="panel">
            <h2>"What leaves this machine"</h2>
            <p>
                "Only what a request you start needs. A food lookup sends the barcode digits,
                plus your USDA FoodData Central key if you saved one. A recipe import fetches
                the page you paste and its image. Your IP address reaches that service like any
                web request does. No name, no account, no entries, no weight and no doses are
                sent."
            </p>
            <p class="dim">
                "No personal data ever leaves this computer. Every entry you log - weight,
                doses, food, water, glucose - stays inside the encrypted database on this
                machine. There is no analytics, no telemetry and no account. Food lookups
                and recipe imports happen only when you start them after consent. The only
                background traffic that can ever exist is the update check in Settings,
                and it runs only when you turn it on: it asks GitHub for the public
                release listing, never downloads or installs anything and sends nothing
                about you."
            </p>
        </section>
        <section class="panel">
            <h2>"FAQ"</h2>
            <div class="faq">
                <h4>"Where is my data stored?"</h4>
                <p>
                    "In a SQLCipher-encrypted SQLite database under your user profile on this
                    machine. The encryption key is generated on first run and held in the OS
                    keyring - not in any file you can browse to."
                </p>
                <h4>"What does the app send during a food lookup?"</h4>
                <p>
                    "The barcode number, plus your USDA FoodData Central key if you saved one.
                    The food database never receives your logs, servings, or any personal data."
                </p>
                <h4>"Why did it ask before looking something up?"</h4>
                <p>
                    "Before the app touches the network for the first time it shows a consent
                    card explaining exactly what is sent. You can turn network access off in
                    Settings - turning it off means the app asks again before the next network
                    action instead of calling out silently."
                </p>
                <h4>"Does it work offline?"</h4>
                <p>
                    "Everything except a fresh food-database lookup or recipe import. Foods
                    already in your local cache work fully offline."
                </p>
                <h4>"Can it see my camera or files?"</h4>
                <p>
                    "The alpha does not use the camera. It reads an image file only when you
                    choose one for a recipe. The permissions list lives in Settings."
                </p>
                <h4>"What does the update check do?"</h4>
                <p>
                    "When you turn it on in Settings, QuietHealth asks GitHub for the public
                    release listing and tells you when a newer release exists. It never
                    downloads, never installs and sends nothing about you. Downloading,
                    verifying the checksums and installing stay manual. It is off until
                    you turn it on."
                </p>
                <h4>"Is this medical advice?"</h4>
                <p>
                    "No. It is a notebook that graphs. Bring the numbers to your doctor."
                </p>
            </div>
        </section>
    }
}
