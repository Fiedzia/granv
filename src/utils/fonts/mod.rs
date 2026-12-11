use cosmic_text::fontdb::Source;
pub use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping};

///List all detected fonts
pub fn list_fonts() {
    // A FontSystem provides access to detected system fonts, create one per application
    let font_system = FontSystem::new();
    for font in font_system.db().faces() {
        let source = match font.source {
            Source::File(ref filename) => &filename.to_string_lossy(),
            Source::SharedFile(ref filename, _) => &filename.to_string_lossy(),
            Source::Binary(_) => "(binary)",
        };

        println!("{}", source);
        println!(
            "    (style: {:?}, monospaced: {}, postscript name: {})",
            font.style, font.monospaced, font.post_script_name
        );
        for family in &font.families {
            println!("    {}", family.0);
        }
    }
}

///Calculate rendered text size
pub fn get_rendered_text_size(
    text: &str,
    mut font_system: &mut FontSystem,
    font_family: &str,
    font_size_pt: &u32,
) -> (u32, u32) {
    // width, height
    //font size in points

    // Text metrics indicate the font size and line height of a buffer
    const DPI: u32 = 96u32;
    let font_size_px = *font_size_pt as f32 * DPI as f32 / 72f32;
    let line_height: f32 = font_size_px * 1.2;
    let metrics = Metrics::new(font_size_px, line_height);

    // A Buffer provides shaping and layout for a UTF-8 string, create one per text widget
    let mut buffer = Buffer::new(&mut font_system, metrics);

    let mut buffer = buffer.borrow_with(&mut font_system);

    // Set a size for the text buffer, in pixels
    //let width = 80.0;
    // The height is unbounded
    //buffer.set_size(Some(width), None);

    // Attributes indicate what font to choose
    let attrs = Attrs::new().family(match font_family {
        "Serif" => Family::Serif,
        "SansSerif" => Family::SansSerif,
        "Cursive" => Family::Cursive,
        "Fantasy" => Family::Fantasy,
        "Monospace" => Family::Monospace,
        _ => Family::Name(font_family),
    });

    // Add some text!
    buffer.set_text(&text, &attrs, Shaping::Advanced, None);

    // Perform shaping as desired
    //buffer.shape_until_scroll(true);

    let metrics = (&mut buffer).metrics();
    let layout_runs = buffer.layout_runs();
    let mut run_width: f32 = 0.0;
    let cnt = layout_runs.count();
    let line_height = (cnt as f32) * metrics.line_height;
    for run in buffer.layout_runs() {
        // Take the max. width of all lines.
        run_width = run_width.max(run.line_w);
    }
    (
        (run_width + 0.5).round() as u32,
        (line_height + 0.5).round() as u32,
    )
}
