//! SVG to PNG with resvg (PowerDocu uses Svg.NET / Graphviz for this).

use std::sync::OnceLock;

use resvg::usvg::{self, FontdbResolver, fontdb};

fn fonts() -> &'static FontdbResolver {
    static R: OnceLock<FontdbResolver> = OnceLock::new();
    R.get_or_init(|| {
        FontdbResolver::new(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            db.set_sans_serif_family("DejaVu Sans");
            db
        })
    })
}

pub fn svg_to_png(svg: &str) -> Option<Vec<u8>> {
    let opt = usvg::Options {
        font_family: "DejaVu Sans".into(),
        ..Default::default()
    };
    let resolvers = usvg::Resolvers {
        font: fonts(),
        ..Default::default()
    };
    // Graphviz writes "Helvetica,sans-Serif"; usvg only knows the lower-case generic name.
    let svg = svg.replace("sans-Serif", "sans-serif");
    let tree = usvg::Tree::from_str(&svg, &opt, &resolvers).ok()?;
    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width().max(1), size.height().max(1))?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().ok()
}
