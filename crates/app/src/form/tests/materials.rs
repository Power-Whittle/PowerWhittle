//! Material drop-downs: what an empty one says.

use super::*;

#[test]
fn a_layer_left_on_the_job_s_material_names_it() {
    // #1006: Layer Properties said "(none)" though the job's Red Oak applies
    let layer = fields(&schema("layer_properties"));
    assert_eq!(
        field(&layer, "material").kind,
        Kind::Material { job_default: true }
    );
    let job = fields(&schema("job_setup"));
    assert_eq!(
        field(&job, "material").kind,
        Kind::Material { job_default: false }
    );
    assert_eq!(empty_material(true, "Red Oak"), "Job's material (Red Oak)");
    assert_eq!(empty_material(true, ""), "(none)");
    assert_eq!(empty_material(false, "Red Oak"), "(none)");
}
