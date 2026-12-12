//! Complete component documentation metadata mirroring `liquidglass.onemorethink.dev`.

/// Single component documentation entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocEntry {
    /// Route slug (`"button"`, `"card"`, etc.).
    pub slug: &'static str,
    /// Display title.
    pub title: &'static str,
    /// Optional status pill (`Some("Updated")` or `Some("New")`).
    pub badge: Option<&'static str>,
    /// One-line lead description.
    pub lead: &'static str,
    /// Source filename shown in the Preview/Code header.
    pub filename: &'static str,
    /// Rust usage snippet shown in the Code tab.
    pub code: &'static str,
    /// Bullet points for "Use it for".
    pub use_for: &'static [&'static str],
    /// Bullet points for "Not for".
    pub not_for: &'static [&'static str],
    /// Props table rows `(name, type, default)`.
    pub props: &'static [(&'static str, &'static str, &'static str)],
}

/// Ordered catalog of all 22 Liquid Glass components.
pub const CATALOG: &[DocEntry] = &[
    DocEntry {
        slug: "button",
        title: "Button",
        badge: Some("Updated"),
        lead: "A button made of glass. Clear glass bends the page behind it; tinted glass takes your background colour.",
        filename: "glass_button.rs",
        code: "glass_button_with(\"Play\")\n    .icon(GlassIcon::Play)\n    .clear()\n    .on_press(|| println!(\"pressed\"))",
        use_for: &[
            "Primary and secondary actions floating over content or structured grids.",
            "Interactive controls needing tactile press glow and optical refraction.",
        ],
        not_for: &[
            "Inline navigation links inside body prose.",
            "Dense toolbar tables with dozens of adjacent buttons.",
        ],
        props: &[
            ("label", "SharedString", "required"),
            ("material", "GlassMaterial", "Clear"),
            ("size", "GlassSize", "Md"),
            ("icon", "Option<GlassIcon>", "None"),
            ("tint", "f32", "0.6"),
        ],
    },
    DocEntry {
        slug: "action-button",
        title: "Action Button",
        badge: None,
        lead: "A button whose trailing icon separates as a gooey glass droplet and merges back into the pill on press.",
        filename: "glass_action_button.rs",
        code: "glass_action_button()\n    .label(\"Deploy\")\n    .pending_label(\"Deploying...\")\n    .success_label(\"Deployed\")",
        use_for: &[
            "Async actions with distinct idle, pending, and confirmed states.",
            "Hero call-to-action flows that benefit from fluid droplet motion.",
        ],
        not_for: &["Simple instantaneous toggles or links."],
        props: &[
            ("label", "SharedString", "required"),
            ("state", "Option<GlassActionState>", "None"),
            ("material", "GlassMaterial", "Clear"),
            ("size", "GlassSize", "Md"),
        ],
    },
    DocEntry {
        slug: "tabs",
        title: "Tabs",
        badge: Some("Updated"),
        lead: "A segmented control whose selection travels as a glass lens.",
        filename: "glass_tabs.rs",
        code: "glass_tabs()\n    .options(vec![\n        GlassTabOption::new(\"day\", \"Day\"),\n        GlassTabOption::new(\"week\", \"Week\"),\n    ])\n    .default_value(\"week\")",
        use_for: &[
            "Switching a view or time range in place: Day / Week / Month / Year.",
            "Mutually exclusive display modes with 2 to 5 options.",
        ],
        not_for: &[
            "Navigating between top-level pages: use links.",
            "Long lists of options: use GlassSelect.",
        ],
        props: &[
            ("options", "Vec<GlassTabOption>", "required"),
            ("value", "Option<SharedString>", "None"),
            ("default_value", "Option<SharedString>", "first"),
            ("size", "GlassSize", "Md"),
        ],
    },
    DocEntry {
        slug: "badge",
        title: "Badge",
        badge: None,
        lead: "A compact clear glass pill with an optional live status indicator.",
        filename: "glass_badge.rs",
        code: "glass_badge_with(\"120fps Native Metal\")\n    .dot_color(hsla(0.39, 0.72, 0.45, 1.0))",
        use_for: &["Compact status chips, live indicators, and version tags."],
        not_for: &["Interactive actions: use GlassButton instead."],
        props: &[
            ("label", "SharedString", "required"),
            ("dot_color", "Option<Hsla>", "None"),
            ("tint", "f32", "0.18"),
        ],
    },
    DocEntry {
        slug: "slide-to-confirm",
        title: "Slide to Confirm",
        badge: Some("Updated"),
        lead: "A deliberate slide-to-confirm control with a clear refracting glass thumb.",
        filename: "glass_slide_to_confirm.rs",
        code: "glass_slide_to_confirm()\n    .label(\"Slide to unlock\")\n    .success_label(\"Unlocked\")\n    .size(GlassSize::Lg)",
        use_for: &["Deliberate confirmations, payments, or unlocking actions."],
        not_for: &["Routine low-risk clicks that should be one tap."],
        props: &[
            ("label", "SharedString", "\"Slide to confirm\""),
            ("success_label", "SharedString", "\"Confirmed\""),
            ("size", "GlassSize", "Md"),
            ("fill", "bool", "true"),
        ],
    },
    DocEntry {
        slug: "card",
        title: "Card",
        badge: None,
        lead: "A card made of frosted glass. Your content sits on it; its face blurs and tints whatever lies behind so the text stays readable, and its rim pulls it towards the centre.",
        filename: "glass_card.rs",
        code: "glass_card()\n    .radius(24.0)\n    .blur(3.5)\n    .child(text(\"Istanbul 16°\"))",
        use_for: &[
            "Widgets and panels floating over rich visuals or colourful backdrops.",
            "Grouping related telemetry, weather, or schedule items.",
        ],
        not_for: &["Flat text articles where plain surfaces read faster."],
        props: &[
            ("material", "GlassMaterial", "Clear"),
            ("optics", "GlassOptics", "Radial"),
            ("blur", "f32", "3.5"),
            ("radius", "f32", "24.0"),
        ],
    },
    DocEntry {
        slug: "slider",
        title: "Slider",
        badge: Some("Updated"),
        lead: "A range slider with a glass thumb: a small pill at rest that opens into a wide lens while you hold it.",
        filename: "glass_slider.rs",
        code: "glass_slider()\n    .label(\"Brightness\")\n    .default_value(40.0)\n    .start_icon(GlassIcon::Moon)\n    .end_icon(GlassIcon::Sun)",
        use_for: &["Picking a value on a continuous range: volume, brightness, zoom."],
        not_for: &["Exact numbers the user must type: use GlassInput."],
        props: &[
            ("value", "Option<f64>", "None"),
            ("default_value", "f64", "40.0"),
            ("min / max / step", "f64", "0 / 100 / 5"),
            ("show_value", "bool", "true"),
        ],
    },
    DocEntry {
        slug: "switch",
        title: "Switch",
        badge: None,
        lead: "An on/off toggle whose knob swells into a clear lens while it crosses the track.",
        filename: "glass_switch.rs",
        code: "glass_switch()\n    .default_checked(true)\n    .label(\"Notifications\")\n    .description(\"Banners and sounds\")",
        use_for: &["A setting that takes effect at once: Wi-Fi, notifications, dark mode."],
        not_for: &["A choice saved later with a form: use GlassCheckbox."],
        props: &[
            ("checked", "Option<bool>", "None"),
            ("default_checked", "bool", "false"),
            ("label", "Option<SharedString>", "None"),
            ("size", "GlassSize", "Md"),
        ],
    },
    DocEntry {
        slug: "checkbox",
        title: "Checkbox",
        badge: None,
        lead: "A checkbox capped with an always-clear bezel glass lens.",
        filename: "glass_checkbox.rs",
        code: "glass_checkbox()\n    .default_checked(true)\n    .label(\"Enable 120Hz shaders\")",
        use_for: &["Multi-select form options and agreement toggles."],
        not_for: &["Instantaneous system switches: use GlassSwitch."],
        props: &[
            ("checked", "Option<bool>", "None"),
            ("shape", "GlassCheckboxShape", "Rounded"),
            ("size", "GlassSize", "Md"),
        ],
    },
    DocEntry {
        slug: "select",
        title: "Select",
        badge: None,
        lead: "A Liquid Glass trigger that opens a frosted popup list built on nsh-base.",
        filename: "glass_select.rs",
        code: "glass_select()\n    .placeholder(\"Choose engine\")\n    .options(vec![GlassSelectOption::new(\"metal\", \"Metal GPU\")])",
        use_for: &["Choosing one option from a list of 5 or more items."],
        not_for: &["2 to 4 quick view modes: use GlassTabs."],
        props: &[
            ("options", "Vec<GlassSelectOption>", "required"),
            ("value", "Option<SharedString>", "None"),
            ("placeholder", "SharedString", "\"Select option\""),
        ],
    },
    DocEntry {
        slug: "button-group",
        title: "Button Group",
        badge: None,
        lead: "Related controls sharing one continuous Liquid Glass body.",
        filename: "glass_button_group.rs",
        code: "glass_button_group()\n    .items(vec![\n        GlassGroupItem::new(\"edit\", \"Edit\").with_icon(GlassIcon::Edit),\n        GlassGroupItem::new(\"share\", \"Share\").with_icon(GlassIcon::Share),\n    ])",
        use_for: &["Floating media, canvas, or document action toolbars."],
        not_for: &["Unrelated actions that belong in separate regions."],
        props: &[
            ("items", "Vec<GlassGroupItem>", "required"),
            ("orientation", "GlassGroupOrientation", "Horizontal"),
            ("material", "GlassMaterial", "Tinted"),
        ],
    },
    DocEntry {
        slug: "dropdown-menu",
        title: "Dropdown Menu",
        badge: None,
        lead: "A glass pill trigger revealing a frosted list of contextual actions.",
        filename: "glass_dropdown_menu.rs",
        code: "glass_dropdown_menu()\n    .trigger_label(\"Actions\")\n    .items(vec![GlassDropdownEntry::new(\"dup\", \"Duplicate\")])",
        use_for: &["Overflow commands and secondary item actions."],
        not_for: &["Value selection in forms: use GlassSelect."],
        props: &[
            ("trigger_label", "SharedString", "\"Actions\""),
            ("items", "Vec<GlassDropdownEntry>", "required"),
        ],
    },
    DocEntry {
        slug: "popover",
        title: "Popover",
        badge: None,
        lead: "A frosted glass card that unfolds from its glass pill trigger.",
        filename: "glass_popover.rs",
        code: "glass_popover()\n    .trigger_label(\"Inspect optics\")\n    .title(\"WGSL Lens\")\n    .description(\"288-byte uniform buffer\")",
        use_for: &["Rich contextual inspectors, mini-forms, and quick settings."],
        not_for: &["Blocking confirmations: use GlassDialog."],
        props: &[
            ("trigger_label", "SharedString", "\"Open popover\""),
            ("title", "Option<SharedString>", "None"),
            ("open", "Option<bool>", "None"),
        ],
    },
    DocEntry {
        slug: "menu",
        title: "Menu",
        badge: Some("New"),
        lead: "An iOS 26 style growing Liquid Glass menu with icons and keyboard shortcuts.",
        filename: "glass_menu.rs",
        code: "glass_menu()\n    .trigger_label(\"File\")\n    .items(vec![GlassMenuItemData::new(\"copy\", \"Copy\").with_shortcut(\"⌘C\")])",
        use_for: &["Structured command menus with shortcuts and destructive dividers."],
        not_for: &["Form field option pickers: use GlassSelect."],
        props: &[
            ("trigger_label", "SharedString", "\"Menu\""),
            ("items", "Vec<GlassMenuItemData>", "required"),
        ],
    },
    DocEntry {
        slug: "search",
        title: "Search",
        badge: None,
        lead: "A glass search field that buds layer droplets at rest and expands into a frosted results card.",
        filename: "glass_search.rs",
        code: "glass_search()\n    .placeholder(\"Search components...\")\n    .items(items)",
        use_for: &["Instant client-side filtering and command discovery."],
        not_for: &["Long multi-line text entry."],
        props: &[
            ("items", "Vec<GlassSearchItem>", "required"),
            ("placeholder", "SharedString", "\"Search components...\""),
        ],
    },
    DocEntry {
        slug: "input",
        title: "Input",
        badge: None,
        lead: "A frosted glass text field whose clear button pinches off as a right-edge SDF droplet.",
        filename: "glass_input.rs",
        code: "glass_input()\n    .placeholder(\"Enter workspace name\")\n    .clearable(true)",
        use_for: &["Single-line text entry inside glass overlays and panels."],
        not_for: &["Long-form document editing."],
        props: &[
            ("value", "Option<SharedString>", "None"),
            ("placeholder", "SharedString", "\"Type something...\""),
            ("clearable", "bool", "true"),
        ],
    },
    DocEntry {
        slug: "dialog",
        title: "Dialog",
        badge: None,
        lead: "An Apple HIG modal alert rising on heavily frosted Liquid Glass.",
        filename: "glass_dialog.rs",
        code: "glass_dialog()\n    .open(open)\n    .title(\"Archive project?\")\n    .confirm_label(\"Archive\")",
        use_for: &["Focused confirmations and critical user decisions."],
        not_for: &["Non-blocking status updates: use GlassToaster."],
        props: &[
            ("open", "Option<bool>", "None"),
            ("title", "SharedString", "required"),
            ("destructive", "bool", "false"),
        ],
    },
    DocEntry {
        slug: "accordion",
        title: "Accordion",
        badge: None,
        lead: "Frosted glass pills or parted tiles that expand smoothly in place.",
        filename: "glass_accordion.rs",
        code: "glass_accordion()\n    .variant(GlassAccordionVariant::Pills)\n    .items(items)",
        use_for: &["Progressive disclosure of FAQs, specs, and grouped settings."],
        not_for: &["Primary navigation or deeply nested trees."],
        props: &[
            ("items", "Vec<GlassAccordionItemData>", "required"),
            ("variant", "GlassAccordionVariant", "Pills"),
        ],
    },
    DocEntry {
        slug: "toast",
        title: "Toast",
        badge: None,
        lead: "Transient frosted glass notifications with optional page-gather ripple.",
        filename: "glass_toast.rs",
        code: "glass_toaster()\n    .toasts(toasts)\n    .on_dismiss(|id| dismiss(id))",
        use_for: &["Brief confirmations, background sync completions, and undo prompts."],
        not_for: &["Critical errors requiring immediate input."],
        props: &[
            ("toasts", "Vec<GlassToastItem>", "required"),
            ("gather_pulse", "bool", "false"),
        ],
    },
    DocEntry {
        slug: "date-reel",
        title: "Date Reel",
        badge: None,
        lead: "Cylindrical drum wheels for dates and times with tabular numerals.",
        filename: "glass_date_reel.rs",
        code: "glass_date_reel()\n    .mode(GlassDateReelMode::DateTime)",
        use_for: &["Compact schedule, alarm, and reminder picking."],
        not_for: &["Multi-week calendar range selection."],
        props: &[
            ("mode", "GlassDateReelMode", "DateTime"),
            ("default_hour", "u32", "10"),
        ],
    },
    DocEntry {
        slug: "carousel",
        title: "Carousel",
        badge: Some("New"),
        lead: "Glass-framed slide deck with floating navigation pills and indicators.",
        filename: "glass_carousel.rs",
        code: "glass_carousel().slides(slides)",
        use_for: &["Curated onboarding highlights and showcase reels."],
        not_for: &["Large searchable catalogs."],
        props: &[("slides", "Vec<GlassCarouselSlide>", "required")],
    },
    DocEntry {
        slug: "sweep",
        title: "Sweep",
        badge: None,
        lead: "Full-screen liquid sweep transition powered by WGSL cosine-palette refraction.",
        filename: "glass_sweep.rs",
        code: "glass_sweep()\n    .active(sweeping)\n    .progress(progress)\n    .direction(GlassSweepDirection::Top)",
        use_for: &["Theme switches and major route transitions."],
        not_for: &["Micro-interactions inside a single control."],
        props: &[
            ("active", "bool", "false"),
            ("progress", "f32", "0.0"),
            ("direction", "GlassSweepDirection", "Top"),
        ],
    },
];

/// Looks up a documentation entry by slug, defaulting to `"button"`.
#[must_use]
pub fn find_entry(slug: &str) -> &'static DocEntry {
    CATALOG
        .iter()
        .find(|e| e.slug == slug)
        .unwrap_or(&CATALOG[0])
}
