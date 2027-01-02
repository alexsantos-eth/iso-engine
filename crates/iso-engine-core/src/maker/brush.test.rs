use super::*;

#[test]
fn a_new_brush_raises_the_ground() {
    let brush = MakerBrush::new(BasicMaterial::Bare);
    assert_eq!(brush.tool, MakerTool::Raise);
    assert_eq!(brush.surface, BasicMaterial::Bare);
    assert_eq!((brush.tint, brush.top, brush.blueprint), (0, None, 0));
}

#[test]
fn every_tool_is_listed_once() {
    let tools: std::collections::HashSet<_> = MakerTool::ALL.into_iter().collect();
    assert_eq!(tools.len(), MakerTool::ALL.len());
}

#[test]
fn a_name_with_an_axis_turns_to_the_other() {
    assert_eq!(turned_id("bench_x").as_deref(), Some("bench_y"));
    assert_eq!(turned_id("wall_y_old").as_deref(), Some("wall_x_old"));
    assert_eq!(turned_id("box"), None);
    assert_eq!(turned_id("sphinx_xy"), None);
}
