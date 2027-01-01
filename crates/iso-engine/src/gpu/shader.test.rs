use super::*;

#[test]
fn an_error_names_the_shader_and_the_reason() {
    let metal = ShaderError::NeedsOpenGl { shader: "depth" };
    assert_eq!(metal.to_string(), "the depth shader needs OpenGL");
    let broken = ShaderError::Rejected {
        shader: "grade",
        reason: "line 3".to_owned(),
    };
    assert_eq!(
        broken.to_string(),
        "the grade shader does not compile: line 3"
    );
}

#[test]
fn the_opaque_pipeline_replaces_what_is_under_it() {
    let pipeline = opaque_pipeline();
    assert!(pipeline.color_blend.is_some() && pipeline.color_blend == pipeline.alpha_blend);
}
