use super::*;

#[test]
fn the_job_s_material_is_drawn_as_its_own_and_a_colour_of_its_own_plain() {
    // Job Setup's woods and plains, found by the colour each puts on the job
    for (material, stock) in [
        (cmd_materials::Material::Walnut, Stock::Walnut),
        (cmd_materials::Material::Mdf, Stock::Mdf),
        (cmd_materials::Material::HdpeWhite, Stock::PlasticWhite),
        (cmd_materials::Material::Aluminium, Stock::Aluminium),
    ] {
        let colour = material.colour().expect("a library material has a colour");
        assert_eq!(stock_of(colour), stock, "{material:?}");
    }
    assert_eq!(stock_of([1, 2, 3]), Stock::Custom([1, 2, 3]));
}

#[test]
fn the_light_dial_moves_the_light_and_a_light_setting_brings_its_own() {
    let mut settings = Settings::default();
    assert_eq!(settings.light(), Lighting::Workshop.light());
    settings.sun = Some((30.0, 20.0));
    let moved = settings.light();
    assert_eq!((moved.azimuth, moved.elevation), (30.0, 20.0));
    // the rest of the light is the setting's
    assert_eq!(moved.size, Lighting::Workshop.light().size);
}

#[test]
fn each_stock_has_a_name() {
    for stock in Stock::ALL {
        let name = panel::stock_name(stock);
        assert!(
            !name.is_empty() && !name.starts_with("final-rendering"),
            "{stock:?}"
        );
    }
}
