//! 120fps native performance benchmark suite with strict regression assertions.

use std::time::Instant;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_liquidglass::{
    GlassAccordionItemData, GlassCarouselSlide, GlassDropdownEntry, GlassGroupItem, GlassIcon,
    GlassMenuItemData, GlassSearchItem, GlassSelectOption, GlassTabOption, GlassToastItem,
    compile_gather_shader, compile_lens_shader, compile_sweep_shader, glass_accordion,
    glass_action_button, glass_badge_with, glass_button_group, glass_button_with, glass_card,
    glass_carousel, glass_checkbox, glass_counter, glass_date_reel, glass_dialog,
    glass_dropdown_menu, glass_input, glass_layer, glass_menu, glass_popover, glass_search,
    glass_select, glass_slide_to_confirm, glass_slider, glass_sweep, glass_switch, glass_tabs,
    glass_toaster,
};
use nsh_testing::Headless;

#[component]
fn AllComponentsBenchRoot() -> impl IntoElement {
    let tick = signal(0_u32);
    view()
        .flex_col()
        .gap_2()
        .p_3()
        .child(glass_layer().child(text("layer")))
        .child(
            glass_button_with("BenchTick")
                .icon(GlassIcon::Play)
                .on_press(move || tick.update(|n| *n += 1)),
        )
        .child(text(move || format!("tick:{}", tick.get())))
        .child(glass_action_button().label("Action"))
        .child(glass_tabs().options(vec![
            GlassTabOption::new("a", "A"),
            GlassTabOption::new("b", "B"),
        ]))
        .child(glass_badge_with("120fps"))
        .child(glass_slide_to_confirm())
        .child(glass_card().child(text("Card")))
        .child(glass_slider().label("Gain"))
        .child(glass_switch().label("Flag"))
        .child(glass_checkbox().label("Opt"))
        .child(glass_select().options(vec![GlassSelectOption::new("1", "One")]))
        .child(glass_button_group().items(vec![GlassGroupItem::new("g", "Group")]))
        .child(glass_dropdown_menu().items(vec![GlassDropdownEntry::new("d", "Drop")]))
        .child(glass_popover().title("Pop"))
        .child(glass_menu().items(vec![GlassMenuItemData::new("m", "Menu")]))
        .child(glass_search().items(vec![GlassSearchItem::new("s", "Search", "Cat")]))
        .child(glass_input())
        .child(glass_dialog().title("Dlg"))
        .child(glass_accordion().items(vec![GlassAccordionItemData::new("a", "Acc", "Body")]))
        .child(glass_toaster().toasts(vec![GlassToastItem::new("t", "Toast")]))
        .child(glass_date_reel())
        .child(glass_carousel().slides(vec![GlassCarouselSlide::new("S1", "Sub")]))
        .child(glass_counter().value(move || f64::from(tick.get())))
        .child(glass_sweep().active(false))
}

#[test]
fn shader_compile_and_all_23_components_meet_120fps_budget() {
    let t_shader = Instant::now();
    let lens = compile_lens_shader().expect("lens shader must compile");
    let gather = compile_gather_shader().expect("gather shader must compile");
    let sweep = compile_sweep_shader().expect("sweep shader must compile");
    let shader_ms = t_shader.elapsed().as_secs_f64() * 1000.0;

    assert!(!lens.animated());
    assert!(!gather.animated());
    assert!(!sweep.animated());
    assert_eq!(lens.uniform_size(), 288);

    let t_mount = Instant::now();
    let mut app = Headless::start(EngineConfig {
        viewport: Size::new(Points(1440.0), Points(900.0)),
        ..EngineConfig::new(Root::of::<AllComponentsBenchRoot>())
    })
    .expect("headless engine must start");
    app.wait_for("text:tick:0")
        .expect("initial tick must mount");
    let mount_ms = t_mount.elapsed().as_secs_f64() * 1000.0;

    let frames = 120_u32;
    let t_frames = Instant::now();
    for _ in 0..frames {
        app.press("BenchTick").expect("press must succeed");
    }
    app.wait_for("text:tick:120")
        .expect("120 rapid presses must settle");
    let total_frames_ms = t_frames.elapsed().as_secs_f64() * 1000.0;
    let per_frame_ms = total_frames_ms / f64::from(frames);

    println!(
        "PERF_SUMMARY shader_compile_ms={shader_ms:.2} uniform_bytes={} mount_23_ms={mount_ms:.2} frame_120_avg_ms={per_frame_ms:.3}",
        lens.uniform_size()
    );

    assert!(
        per_frame_ms < 8.33,
        "average frame update {per_frame_ms:.3}ms exceeded 120fps budget (8.33ms)"
    );
}
