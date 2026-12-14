use morphorm::*;
use morphorm_ecs::*;

// A node whose min is larger than its max must not panic in `f32::clamp`. Which bound wins is not asserted.
fn layout_with_inverted_constraints(layout_type: LayoutType, stretch: bool) -> Rect {
    let mut world = World::default();

    let root = world.add(None);
    world.set_width(root, Units::Pixels(600.0));
    world.set_height(root, Units::Pixels(600.0));
    world.set_alignment(root, Alignment::TopLeft);
    world.set_layout_type(root, layout_type);

    let node = world.add(Some(root));
    if stretch {
        world.set_width(node, Units::Stretch(1.0));
        world.set_height(node, Units::Stretch(1.0));
    } else {
        world.set_width(node, Units::Pixels(400.0));
        world.set_height(node, Units::Pixels(400.0));
    }
    world.set_min_width(node, Units::Pixels(200.0));
    world.set_max_width(node, Units::Pixels(100.0));
    world.set_min_height(node, Units::Pixels(200.0));
    world.set_max_height(node, Units::Pixels(100.0));

    root.layout(&mut world.cache, &world.tree, &world.store, &mut ());

    *world.cache.bounds(node).unwrap()
}

fn assert_sane(bounds: Rect) {
    for size in [bounds.width, bounds.height] {
        assert!((100.0..=200.0).contains(&size), "size {size} is outside the min/max range");
    }
}

#[test]
fn inverted_constraints_row_stretch() {
    let bounds = layout_with_inverted_constraints(LayoutType::Row, true);
    assert_sane(bounds);
}

#[test]
fn inverted_constraints_row_pixels() {
    let bounds = layout_with_inverted_constraints(LayoutType::Row, false);
    assert_sane(bounds);
}

#[test]
fn inverted_constraints_column_stretch() {
    let bounds = layout_with_inverted_constraints(LayoutType::Column, true);
    assert_sane(bounds);
}

#[test]
fn inverted_constraints_column_pixels() {
    let bounds = layout_with_inverted_constraints(LayoutType::Column, false);
    assert_sane(bounds);
}

#[test]
fn inverted_constraints_overlay_stretch() {
    let bounds = layout_with_inverted_constraints(LayoutType::Overlay, true);
    assert_sane(bounds);
}

#[test]
fn inverted_constraints_overlay_pixels() {
    let bounds = layout_with_inverted_constraints(LayoutType::Overlay, false);
    assert_sane(bounds);
}
