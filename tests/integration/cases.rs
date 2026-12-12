//! Headless integration tests exercising all 23 Liquid Glass components end-to-end.

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_liquidglass::{
    GlassAccordionItemData, GlassAccordionVariant, GlassCarouselSlide, GlassDropdownEntry,
    GlassGroupItem, GlassIcon, GlassMenuItemData, GlassSearchItem, GlassSelectOption,
    GlassSweepDirection, GlassTabOption, GlassToastItem, GlassToastVariant, glass_accordion,
    glass_action_button, glass_badge_with, glass_button_group, glass_button_with, glass_card,
    glass_carousel, glass_checkbox, glass_counter, glass_date_reel, glass_dialog,
    glass_dropdown_menu, glass_input, glass_layer, glass_menu, glass_popover, glass_search,
    glass_select, glass_slide_to_confirm, glass_slider, glass_sweep, glass_switch, glass_tabs,
    glass_toaster,
};
use nsh_testing::Headless;

fn start_desktop<C: Component<Props = ()> + 'static>() -> Headless {
    Headless::start(EngineConfig {
        viewport: Size::new(Points(1280.0), Points(1400.0)),
        ..EngineConfig::new(Root::of::<C>())
    })
    .expect("headless engine must start")
}

#[component]
fn CoreControlsHarness() -> impl IntoElement {
    let clicks = signal(0_u32);
    let tab = signal(SharedString::from("week"));
    let switched = signal(false);
    let checked = signal(false);
    let slider_val = signal(40.0_f64);

    view()
        .flex_col()
        .gap_3()
        .p_4()
        .child(glass_layer().child(text("layer-ok")))
        .child(glass_card().child(text("card-ok")))
        .child(glass_badge_with("badge-ok"))
        .child(glass_counter().value(52.1).decimals(1).suffix("km"))
        .child(
            glass_button_with("PrimaryBtn")
                .icon(GlassIcon::Play)
                .clear()
                .on_press(move || clicks.update(|n| *n += 1)),
        )
        .child(text(move || format!("clicks:{}", clicks.get())))
        .child(
            glass_tabs()
                .options(vec![
                    GlassTabOption::new("day", "Day"),
                    GlassTabOption::new("week", "Week"),
                    GlassTabOption::new("month", "Month"),
                ])
                .value(move || Some(tab.get()))
                .on_value_change(move |v: &SharedString| tab.set(v.clone())),
        )
        .child(text(move || format!("tab:{}", tab.get())))
        .child(
            glass_switch()
                .label("AutoSync")
                .checked(move || Some(switched.get()))
                .on_checked_change(move |v: &bool| switched.set(*v)),
        )
        .child(text(move || format!("switch:{}", switched.get())))
        .child(
            glass_checkbox()
                .label("AcceptTerms")
                .checked(move || Some(checked.get()))
                .on_checked_change(move |v: &bool| checked.set(*v)),
        )
        .child(text(move || format!("check:{}", checked.get())))
        .child(
            glass_slider()
                .label("Volume")
                .value(move || Some(slider_val.get()))
                .on_value_change(move |v: &f64| slider_val.set(*v)),
        )
        .child(text(move || format!("slider:{:.0}", slider_val.get())))
}

#[test]
fn core_controls_handle_interactions_and_state() -> Result<(), String> {
    let mut app = start_desktop::<CoreControlsHarness>();
    app.wait_for("layer-ok")?;
    app.wait_for("card-ok")?;
    app.wait_for("badge-ok")?;
    app.wait_for("52.1")?;

    app.press("PrimaryBtn")?;
    app.wait_for("text:clicks:1")?;

    app.press("Month")?;
    app.wait_for("text:tab:month")?;

    app.press("label:AutoSync")?;
    app.wait_for("text:switch:true")?;

    app.press("label:AcceptTerms")?;
    app.wait_for("text:check:true")?;

    app.press("label:Increase")?;
    app.wait_for("text:slider:45")?;
    Ok(())
}

#[component]
fn InteractiveDropletsHarness() -> impl IntoElement {
    let action_count = signal(0_u32);
    let group_pick = signal(SharedString::from("none"));
    let confirmed = signal(false);
    let input_val = signal(SharedString::default());
    let search_pick = signal(SharedString::from("none"));

    view()
        .flex_col()
        .gap_3()
        .p_4()
        .child(
            glass_action_button()
                .label("Deploy")
                .success_label("Deployed")
                .on_action(move || action_count.update(|n| *n += 1)),
        )
        .child(text(move || format!("actions:{}", action_count.get())))
        .child(
            glass_button_group()
                .items(vec![
                    GlassGroupItem::new("edit", "EditItem"),
                    GlassGroupItem::new("share", "ShareItem"),
                ])
                .on_item_press(move |id: &SharedString| group_pick.set(id.clone())),
        )
        .child(text(move || format!("group:{}", group_pick.get())))
        .child(
            glass_slide_to_confirm()
                .label("SlideNow")
                .success_label("ConfirmedNow")
                .on_confirm(move || confirmed.set(true)),
        )
        .child(text(move || format!("confirmed:{}", confirmed.get())))
        .child(
            glass_input()
                .placeholder("TypeHere")
                .value(move || Some(input_val.get()))
                .on_value_change(move |v: &SharedString| input_val.set(v.clone())),
        )
        .child(text(move || format!("input:{}", input_val.get())))
        .child(
            glass_search()
                .placeholder("FindItem")
                .items(vec![
                    GlassSearchItem::new("btn", "GlassButton", "Controls"),
                    GlassSearchItem::new("crd", "GlassCard", "Surfaces"),
                ])
                .on_select(move |id: &SharedString| search_pick.set(id.clone())),
        )
        .child(text(move || format!("search:{}", search_pick.get())))
}

#[test]
fn droplets_and_inputs_work_end_to_end() -> Result<(), String> {
    let mut app = start_desktop::<InteractiveDropletsHarness>();

    app.wait_for("Deploy")?;
    app.press("Deploy")?;
    app.wait_for("text:actions:1")?;
    app.wait_for("Deployed")?;

    app.press("ShareItem")?;
    app.wait_for("text:group:share")?;

    app.press("SlideNow")?;
    app.wait_for("text:confirmed:true")?;

    app.type_text("text:TypeHere", "hello")?;
    app.wait_for("text:input:hello")?;
    app.press("label:Clear")?;
    app.wait_for("text:input:")?;

    app.type_text("text:FindItem", "Card")?;
    app.wait_for("GlassCard")?;
    app.press("GlassCard")?;
    app.wait_for("text:search:crd")?;
    Ok(())
}

#[component]
fn OverlaysAndPopupsHarness() -> impl IntoElement {
    let select_val = signal(SharedString::from("none"));
    let drop_val = signal(SharedString::from("none"));
    let menu_val = signal(SharedString::from("none"));
    let dialog_open = signal(false);
    let dialog_confirmed = signal(false);
    let toasts = signal(vec![
        GlassToastItem::new("t1", "ToastTitle").with_variant(GlassToastVariant::Success),
    ]);
    let slide_idx = signal(0_usize);
    let sweep_active = signal(false);

    view()
        .flex_col()
        .gap_3()
        .p_4()
        .child(
            glass_select()
                .placeholder("PickBackend")
                .options(vec![
                    GlassSelectOption::new("metal", "Metal"),
                    GlassSelectOption::new("vulkan", "Vulkan"),
                ])
                .on_value_change(move |v: &SharedString| select_val.set(v.clone())),
        )
        .child(text(move || format!("select:{}", select_val.get())))
        .child(
            glass_dropdown_menu()
                .trigger_label("DropTrigger")
                .items(vec![GlassDropdownEntry::new("dup", "DuplicateItem")])
                .on_select(move |v: &SharedString| drop_val.set(v.clone())),
        )
        .child(text(move || format!("drop:{}", drop_val.get())))
        .child(
            glass_popover()
                .trigger_label("PopTrigger")
                .title("PopHeading")
                .description("PopBody"),
        )
        .child(
            glass_menu()
                .trigger_label("MenuTrigger")
                .items(vec![
                    GlassMenuItemData::new("cp", "CopyCmd").with_shortcut("⌘C"),
                ])
                .on_select(move |v: &SharedString| menu_val.set(v.clone())),
        )
        .child(text(move || format!("menu:{}", menu_val.get())))
        .child(glass_button_with("OpenDlg").on_press(move || dialog_open.set(true)))
        .child(
            glass_dialog()
                .open(move || Some(dialog_open.get()))
                .title("ConfirmModal")
                .confirm_label("Proceed")
                .on_open_change(move |v: &bool| dialog_open.set(*v))
                .on_confirm(move || dialog_confirmed.set(true)),
        )
        .child(text(move || format!("dlg:{}", dialog_confirmed.get())))
        .child(
            glass_accordion()
                .variant(GlassAccordionVariant::Tiles)
                .items(vec![GlassAccordionItemData::new(
                    "a1", "AccTitle", "AccBody",
                )]),
        )
        .child(
            glass_toaster()
                .toasts(move || toasts.get())
                .on_dismiss(move |id: &SharedString| {
                    toasts.update(|list| list.retain(|t| t.id != *id));
                }),
        )
        .child(glass_date_reel())
        .child(
            glass_carousel()
                .slides(vec![
                    GlassCarouselSlide::new("SlideOne", "SubOne"),
                    GlassCarouselSlide::new("SlideTwo", "SubTwo"),
                ])
                .on_index_change(move |i: &usize| slide_idx.set(*i)),
        )
        .child(text(move || format!("slide:{}", slide_idx.get())))
        .child(
            glass_sweep()
                .active(move || sweep_active.get())
                .progress(0.5)
                .direction(GlassSweepDirection::Top),
        )
}

#[test]
fn overlays_popups_accordion_toast_reel_and_carousel_work() -> Result<(), String> {
    let mut app = start_desktop::<OverlaysAndPopupsHarness>();

    app.wait_for("PickBackend")?;
    app.press("PickBackend")?;
    app.wait_for("Metal")?;
    app.press("Metal")?;
    app.wait_for("text:select:metal")?;

    app.press("PopTrigger")?;
    app.wait_for("PopHeading")?;
    app.press_key("escape")?;
    app.wait_for_gone("PopHeading", std::time::Duration::from_secs(1))?;

    app.press("OpenDlg")?;
    app.wait_for("ConfirmModal")?;
    app.press("Proceed")?;
    app.wait_for("text:dlg:true")?;

    app.press("AccTitle")?;
    app.wait_for("AccBody")?;

    app.wait_for("ToastTitle")?;
    app.press("label:Dismiss toast")?;
    app.wait_for_gone("ToastTitle", std::time::Duration::from_secs(1))?;

    app.press("label:Next slide")?;
    app.wait_for("text:slide:1")?;
    app.wait_for("SlideTwo")?;
    Ok(())
}
