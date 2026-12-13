//! A small Word (.docx) writer. Port of PowerDocu's WordDocBuilder (which
//! uses the Open XML SDK): the same styles (assets/styles.xml from
//! PowerDocu), tables, header rows, bold runs, images and links.
//!
//! Elements are kept as WordprocessingML strings. `E` is the equivalent of
//! the OpenXmlElement values that PowerDocu passes to CreateRow.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Result;

pub const PAGE_WIDTH: i64 = 11906;
pub const PAGE_HEIGHT: i64 = 16838;
pub const PAGE_MARGIN: i64 = 1000;
const DOC_SIZE_PER_PIXEL: f64 = 15.0;
pub const CELL_HEADER_BACKGROUND: &str = "E5E5FF";
const CHAR_STYLE_BOLD: &str = "PowerDocuBold";
pub const TABLE_STYLE_SINGLE: &str = "PowerDocuTable";
pub const TABLE_STYLE_NONE: &str = "PowerDocuTableNone";
pub const TABLE_STYLE_OUTER_ONLY: &str = "PowerDocuTableOuterOnly";
const STYLES: &str = include_str!("../../assets/styles.xml");

/// XML-escape text for element content and attributes.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            // characters that are not allowed in XML 1.0
            '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' => {}
            c => o.push(c),
        }
    }
    o
}

/// `new Text(s)`
pub fn wt(s: &str) -> String {
    let preserve = s.starts_with(' ') || s.ends_with(' ') || s.contains("  ") || s.contains('\t');
    if preserve {
        format!("<w:t xml:space=\"preserve\">{}</w:t>", esc(s))
    } else {
        format!("<w:t>{}</w:t>", esc(s))
    }
}

/// An element that can be put in a table cell or run.
#[derive(Clone, Debug)]
pub enum E {
    /// `new Text(...)`
    Text(String),
    /// A complete `<w:r>` (for example from CreateRunWithLinebreaks).
    Run(String),
    /// A complete `<w:p>`.
    Para(String),
    /// A table.
    Table(Table),
    /// A complete `<w:hyperlink>`.
    Link(String),
    /// A complete `<w:drawing>`.
    Drawing(String),
    /// A complete `<w:tc>`.
    Cell(String),
}

pub fn text(s: impl AsRef<str>) -> E {
    E::Text(s.as_ref().to_string())
}

/// Run content of an element (what goes inside `<w:r>`).
fn run_content(e: &E) -> String {
    match e {
        E::Text(t) => wt(t),
        E::Drawing(d) => d.clone(),
        _ => String::new(),
    }
}

/// `new Run(content)`
pub fn run(e: &E) -> String {
    match e {
        E::Run(r) => r.clone(),
        other => format!("<w:r>{}</w:r>", run_content(other)),
    }
}

/// `new Run()` (empty).
pub fn empty_run() -> String {
    "<w:r/>".into()
}

/// CreateBoldRun
pub fn bold_run(e: &E) -> String {
    let rpr = format!("<w:rPr><w:rStyle w:val=\"{CHAR_STYLE_BOLD}\"/></w:rPr>");
    match e {
        E::Run(r) => match r.strip_prefix("<w:r>") {
            Some(rest) => format!("<w:r>{rpr}{rest}"),
            None => r.clone(),
        },
        other => format!("<w:r>{rpr}{}</w:r>", run_content(other)),
    }
}

/// `new Paragraph(children)`
pub fn para(children: &str) -> String {
    if children.is_empty() {
        "<w:p/>".into()
    } else {
        format!("<w:p>{children}</w:p>")
    }
}

/// A paragraph with a style.
pub fn para_style(style: &str, children: &str) -> String {
    format!(
        "<w:p><w:pPr><w:pStyle w:val=\"{}\"/></w:pPr>{children}</w:p>",
        esc(style)
    )
}

/// A centred paragraph.
pub fn para_center(children: &str) -> String {
    format!("<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr>{children}</w:p>")
}

/// CreateRunWithLinebreaks
pub fn run_with_linebreaks(t: &str) -> E {
    let t = t.replace("\r\n", "\n");
    let mut r = String::from("<w:r>");
    let lines: Vec<&str> = t.split('\n').collect();
    for (i, l) in lines.iter().enumerate() {
        r.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", esc(l)));
        if i + 1 < lines.len() {
            r.push_str("<w:br/>");
        }
    }
    r.push_str("</w:r>");
    E::Run(r)
}

/// A run with text and a `<w:br/>` after each line (the AI model prompt style).
pub fn run_lines_with_breaks(lines: &[&str]) -> E {
    let mut r = String::from("<w:r>");
    for l in lines {
        r.push_str(&wt(l));
        r.push_str("<w:br/>");
    }
    r.push_str("</w:r>");
    E::Run(r)
}

/// Shading of a table cell.
pub fn shading(fill: &str) -> String {
    format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>")
}

#[derive(Clone, Debug)]
pub struct Table {
    pub style: String,
    pub factor: f64,
    pub rows: Vec<String>,
}

impl Table {
    /// CreateTable()
    pub fn new() -> Self {
        Self::styled(TABLE_STYLE_SINGLE, 1.0)
    }
    /// CreateTable(BorderValues.None)
    pub fn none() -> Self {
        Self::styled(TABLE_STYLE_NONE, 1.0)
    }
    pub fn with_factor(factor: f64) -> Self {
        Self::styled(TABLE_STYLE_SINGLE, factor)
    }
    pub fn styled(style: &str, factor: f64) -> Self {
        Table {
            style: style.to_string(),
            factor,
            rows: Vec::new(),
        }
    }
    pub fn push(&mut self, row: String) {
        self.rows.push(row);
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn xml(&self) -> String {
        format!(
            "<w:tbl><w:tblPr><w:tblStyle w:val=\"{}\"/><w:tblW w:w=\"5000\" w:type=\"pct\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"{}\"/><w:gridCol w:w=\"{}\"/></w:tblGrid>{}</w:tbl>",
            self.style,
            (1822.0 * self.factor).round() as i64,
            (8300.0 * self.factor).round() as i64,
            self.rows.concat()
        )
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

/// A table cell from block content (paragraphs or tables). A cell must end
/// with a paragraph.
pub fn cell(props: &str, content: &str) -> String {
    let content = if content.is_empty() {
        "<w:p/>"
    } else {
        content
    };
    if props.is_empty() {
        format!("<w:tc>{content}</w:tc>")
    } else {
        format!("<w:tc><w:tcPr>{props}</w:tcPr>{content}</w:tc>")
    }
}

/// A table followed by an empty paragraph (`tc.Append(table, new Paragraph())`).
pub fn table_block(t: &Table) -> String {
    format!("{}<w:p/>", t.xml())
}

/// CreateRow
pub fn row(cells: &[E]) -> String {
    let mut tr = String::from("<w:tr>");
    let mut first = true;
    let n = cells.len();
    for c in cells {
        if let E::Cell(tc) = c {
            tr.push_str(tc);
            continue;
        }
        let make_bold = first && n > 1;
        let mut props = String::new();
        if make_bold {
            first = false;
            let w = if matches!(c, E::Drawing(_)) {
                "100"
            } else {
                "900"
            };
            props = format!("<w:tcW w:w=\"{w}\" w:type=\"pct\"/>");
        }
        let content = match c {
            E::Table(t) => table_block(t),
            E::Link(h) => para(h),
            E::Para(p) => p.clone(),
            other => {
                let r = if make_bold {
                    bold_run(other)
                } else {
                    run(other)
                };
                para(&r)
            }
        };
        tr.push_str(&cell(&props, &content));
    }
    tr.push_str("</w:tr>");
    tr
}

/// CreateHeaderRow
pub fn header_row(cells: &[E]) -> String {
    let mut tr = String::from("<w:tr>");
    for c in cells {
        tr.push_str(&cell(&shading(CELL_HEADER_BACKGROUND), &para(&bold_run(c))));
    }
    tr.push_str("</w:tr>");
    tr
}

/// CreateMergedRow
pub fn merged_row(e: &E, span: usize, colour: &str) -> String {
    format!(
        "<w:tr>{}</w:tr>",
        cell(
            &format!("<w:gridSpan w:val=\"{span}\"/>{}", shading(colour)),
            &para(&bold_run(e))
        )
    )
}

/// A hyperlink to a bookmark in the same document.
pub fn anchor_link(text: &str, anchor: &str) -> E {
    E::Link(format!(
        "<w:hyperlink w:anchor=\"{}\" w:docLocation=\"\"><w:r>{}</w:r></w:hyperlink>",
        esc(anchor),
        wt(text)
    ))
}

/// A bookmark around nothing, used as a link target.
pub fn bookmark(id: u32, name: &str) -> String {
    format!(
        "<w:bookmarkStart w:id=\"{id}\" w:name=\"{}\"/><w:bookmarkEnd w:id=\"{id}\"/>",
        esc(name)
    )
}

/// CreateMD5Hash (upper-case hex of the ASCII bytes).
pub fn md5_hash(input: &str) -> String {
    let bytes: Vec<u8> = input
        .chars()
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
        .collect();
    format!("{:X}", md5::compute(&bytes))
}

struct Rel {
    id: String,
    kind: &'static str,
    target: String,
    external: bool,
}

const REL_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const REL_LINK: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

/// The document being written (WordprocessingDocument + MainDocumentPart).
pub struct Docx {
    pub body: String,
    rels: Vec<Rel>,
    media: Vec<(String, Vec<u8>)>,
    svg_images: HashMap<String, (String, String)>,
    png_images: HashMap<String, String>,
    next_id: u32,
    seed: u64,
    toc: bool,
    template: Option<PathBuf>,
    pub max_image_width: i64,
    pub max_image_height: i64,
}

impl Docx {
    pub fn new(template: Option<&Path>) -> Self {
        Docx {
            body: String::new(),
            rels: Vec::new(),
            media: Vec::new(),
            svg_images: HashMap::new(),
            png_images: HashMap::new(),
            next_id: 100000,
            seed: 0x9E37_79B9_7F4A_7C15,
            toc: false,
            template: template.map(Path::to_path_buf),
            max_image_width: PAGE_WIDTH - 2 * PAGE_MARGIN,
            max_image_height: PAGE_HEIGHT - 2 * PAGE_MARGIN,
        }
    }

    /// body.Append(xml)
    pub fn push(&mut self, xml: &str) {
        self.body.push_str(xml);
    }

    /// body.Append(table)
    pub fn table(&mut self, t: &Table) {
        self.body.push_str(&t.xml());
    }

    /// body.AppendChild(new Paragraph(new Run()))
    pub fn empty_para(&mut self) {
        self.body.push_str("<w:p><w:r/></w:p>");
    }

    /// body.AppendChild(new Paragraph(new Run(new Break())))
    pub fn break_para(&mut self) {
        self.body.push_str("<w:p><w:r><w:br/></w:r></w:p>");
    }

    /// A paragraph with one run of text.
    pub fn text_para(&mut self, t: &str) {
        self.body.push_str(&para(&run(&text(t))));
    }

    /// AddHeading
    pub fn heading(&mut self, t: &str, style: &str) {
        self.body.push_str(&para_style(style, &run(&text(t))));
    }

    /// AddHeading with a bookmark (for links to this heading).
    pub fn heading_bookmark(&mut self, t: &str, style: &str, name: &str) {
        let id = self.id();
        self.body.push_str(&para_style(
            style,
            &format!("{}{}", bookmark(id, name), run(&text(t))),
        ));
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn random_hex(&mut self) -> String {
        // xorshift: the same file for the same input
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        format!("{:08X}", (self.seed >> 32) as u32 & 0x7FFF_FFFF)
    }

    fn add_rel(&mut self, kind: &'static str, target: String, external: bool) -> String {
        let id = format!("rId{}", self.rels.len() + 10);
        self.rels.push(Rel {
            id: id.clone(),
            kind,
            target,
            external,
        });
        id
    }

    /// AddImagePart + FeedData: returns the relationship id.
    pub fn add_image(&mut self, data: Vec<u8>, ext: &str) -> String {
        let hash = format!("{:x}.{ext}", md5::compute(&data));
        if let Some(id) = self.png_images.get(&hash) {
            return id.clone();
        }
        let name = format!("image{}.{ext}", self.media.len() + 1);
        self.media.push((name.clone(), data));
        let id = self.add_rel(REL_IMAGE, format!("media/{name}"), false);
        self.png_images.insert(hash, id.clone());
        id
    }

    /// An external hyperlink.
    pub fn hyperlink(&mut self, t: &str, url: &str) -> E {
        E::Link(self.hyperlink_run(&run(&text(t)), url))
    }

    /// An external hyperlink around a run.
    pub fn hyperlink_run(&mut self, run_xml: &str, url: &str) -> String {
        let id = self.add_rel(REL_LINK, url.to_string(), true);
        format!("<w:hyperlink r:id=\"{id}\" w:history=\"1\">{run_xml}</w:hyperlink>")
    }

    /// The image size in pixels, limited to the page (as InsertImage).
    fn fit(&self, mut w: i64, mut h: i64) -> (i64, i64) {
        let mw = self.max_image_width as f64 / DOC_SIZE_PER_PIXEL;
        let mh = self.max_image_height as f64 / DOC_SIZE_PER_PIXEL;
        if mw < w as f64 {
            h = (h as f64 * (mw / w as f64)) as i64;
            w = mw.round() as i64;
        }
        if mh < h as f64 {
            w = (w as f64 * (mh / h as f64)) as i64;
            h = mh.round() as i64;
        }
        (w, h)
    }

    fn drawing(&mut self, blip: &str, w: i64, h: i64) -> E {
        let (w, h) = self.fit(w, h);
        let (cx, cy) = (w * 9525, h * 9525);
        let hex = self.random_hex();
        let id = self.id();
        E::Drawing(format!(
            "<w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\" wp14:anchorId=\"{hex}\" wp14:editId=\"{hex}\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr id=\"{id}\" name=\"Picture {id}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:nvPicPr><pic:cNvPr id=\"{}\" name=\"New Bitmap Image{}.png\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill>{blip}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>",
            id + 1,
            id + 1
        ))
    }

    /// InsertImage: a picture with the given size in pixels.
    pub fn image(&mut self, rel_id: &str, w: i64, h: i64) -> E {
        let blip = format!(
            "<a:blip r:embed=\"{rel_id}\" cstate=\"print\"><a:extLst><a:ext uri=\"{{28A0092B-C50C-407E-A947-70E740481C1C}}\"/></a:extLst></a:blip>"
        );
        self.drawing(&blip, w, h)
    }

    /// A PNG image from bytes, at its own size.
    pub fn png(&mut self, data: Vec<u8>) -> Option<E> {
        let (w, h) = png_size(&data)?;
        let id = self.add_image(data, "png");
        Some(self.image(&id, w as i64, h as i64))
    }

    /// A PNG image from a file, at its own size.
    pub fn png_file(&mut self, path: &Path) -> Option<E> {
        self.png(std::fs::read(path).ok()?)
    }

    /// InsertSvgImage: the SVG, with a PNG copy for programs that cannot
    /// show SVG (PowerDocu adds the SVG only).
    pub fn svg(&mut self, svg: &str, w: i64, h: i64) -> E {
        let hash = md5_hash(svg);
        let (svg_id, png_id) = match self.svg_images.get(&hash) {
            Some(ids) => ids.clone(),
            None => {
                let name = format!("image{}.svg", self.media.len() + 1);
                self.media.push((name.clone(), svg.as_bytes().to_vec()));
                let svg_id = self.add_rel(REL_IMAGE, format!("media/{name}"), false);
                let png_id = crate::graph::png::svg_to_png(svg)
                    .map(|p| self.add_image(p, "png"))
                    .unwrap_or_default();
                self.svg_images
                    .insert(hash, (svg_id.clone(), png_id.clone()));
                (svg_id, png_id)
            }
        };
        self.svg_drawing(&svg_id, &png_id, w, h)
    }

    fn svg_drawing(&mut self, svg_id: &str, png_id: &str, w: i64, h: i64) -> E {
        let blip = format!(
            "<a:blip r:embed=\"{png_id}\" cstate=\"print\"><a:extLst><a:ext uri=\"{{28A0092B-C50C-407E-A947-70E740481C1C}}\"><a14:useLocalDpi xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" val=\"0\"/></a:ext><a:ext uri=\"{{96DAC541-7B7A-43D3-8B79-37D633B846F1}}\"><asvg:svgBlip xmlns:asvg=\"http://schemas.microsoft.com/office/drawing/2016/SVG/main\" r:embed=\"{svg_id}\"/></a:ext></a:extLst></a:blip>"
        );
        self.drawing(&blip, w, h)
    }

    /// InsertSvgImage(svgRelationshipId, imgRelationshipId, w, h): an SVG
    /// file with its own PNG copy.
    pub fn svg_and_png(&mut self, svg: Vec<u8>, png: Vec<u8>, w: i64, h: i64) -> E {
        let name = format!("image{}.svg", self.media.len() + 1);
        self.media.push((name.clone(), svg));
        let svg_id = self.add_rel(REL_IMAGE, format!("media/{name}"), false);
        let png_id = self.add_image(png, "png");
        self.svg_drawing(&svg_id, &png_id, w, h)
    }

    /// An SVG file, at the size in its width/height attributes (pt → px as
    /// Svg.NET does: 1pt = 1.333px is not applied; PowerDocu uses the
    /// document's Width/Height values).
    pub fn svg_file(&mut self, path: &Path) -> Option<E> {
        let svg = std::fs::read_to_string(path).ok()?;
        let (w, h) = svg_size(&svg)?;
        Some(self.svg(&svg, w, h))
    }

    /// AddTableOfContents
    pub fn table_of_contents(&mut self) {
        self.heading("Table of Contents", "Heading1");
        self.body.push_str("<w:sdt><w:sdtPr><w:docPartObj><w:docPartGallery w:val=\"Table of Contents\"/><w:docPartUnique/></w:docPartObj></w:sdtPr><w:sdtContent><w:p><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-3\" \\h \\z \\u </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>Right-click to update this Table of Contents field.</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:sdtContent></w:sdt>");
        self.body
            .push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
        self.toc = true;
    }

    /// Write `<path>.docx` (or .docm for a .docm template). Returns the file name.
    pub fn save(&self, path_without_ext: &Path) -> Result<PathBuf> {
        let ext = match &self.template {
            Some(t)
                if t.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("docm")) =>
            {
                "docm"
            }
            _ => "docx",
        };
        let file = PathBuf::from(format!("{}.{ext}", path_without_ext.display()));
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        match &self.template {
            Some(t) => self.save_with_template(t, &file)?,
            None => self.save_new(&file)?,
        }
        Ok(file)
    }

    fn document_xml(&self, sect: &str, ns_extra: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><w:document {NAMESPACES}{ns_extra}><w:body>{}{sect}</w:body></w:document>",
            self.body
        )
    }

    fn rels_xml(&self, base: &[(String, String, String)]) -> String {
        let mut s = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        for (id, kind, target) in base {
            s.push_str(&format!(
                "<Relationship Type=\"{kind}\" Target=\"{}\" Id=\"{id}\"/>",
                esc(target)
            ));
        }
        for r in &self.rels {
            s.push_str(&format!(
                "<Relationship Type=\"{}\" Target=\"{}\"{} Id=\"{}\"/>",
                r.kind,
                esc(&r.target),
                if r.external {
                    " TargetMode=\"External\""
                } else {
                    ""
                },
                r.id
            ));
        }
        s.push_str("</Relationships>");
        s
    }

    fn settings_xml(&self) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><w:settings xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:hideSpellingErrors/><w:hideGrammaticalErrors/>{}<w:compat><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/></w:compat></w:settings>",
            if self.toc {
                "<w:updateFields w:val=\"false\"/>"
            } else {
                ""
            }
        )
    }

    fn save_new(&self, file: &Path) -> Result<()> {
        let f = std::fs::File::create(file)?;
        let mut z = zip::ZipWriter::new(f);
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        z.start_file("[Content_Types].xml", opt)?;
        z.write_all(CONTENT_TYPES.as_bytes())?;
        z.start_file("_rels/.rels", opt)?;
        z.write_all(ROOT_RELS.as_bytes())?;
        z.start_file("word/document.xml", opt)?;
        let sect = format!(
            "<w:sectPr><w:pgSz w:w=\"{PAGE_WIDTH}\" w:h=\"{PAGE_HEIGHT}\"/><w:pgMar w:top=\"{PAGE_MARGIN}\" w:right=\"{PAGE_MARGIN}\" w:bottom=\"{PAGE_MARGIN}\" w:left=\"{PAGE_MARGIN}\" w:header=\"0\" w:footer=\"0\" w:gutter=\"0\"/></w:sectPr>"
        );
        z.write_all(self.document_xml(&sect, "").as_bytes())?;
        z.start_file("word/styles.xml", opt)?;
        z.write_all(STYLES.as_bytes())?;
        z.start_file("word/settings.xml", opt)?;
        z.write_all(self.settings_xml().as_bytes())?;
        z.start_file("word/_rels/document.xml.rels", opt)?;
        let base = vec![
            (
                "rId1".to_string(),
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"
                    .to_string(),
                "styles.xml".to_string(),
            ),
            (
                "rId2".to_string(),
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings"
                    .to_string(),
                "settings.xml".to_string(),
            ),
        ];
        z.write_all(self.rels_xml(&base).as_bytes())?;
        for (name, data) in &self.media {
            z.start_file(format!("word/media/{name}"), opt)?;
            z.write_all(data)?;
        }
        z.finish()?;
        Ok(())
    }

    /// Use a Word template (.docx, .dotx or .docm): keep its parts, add the
    /// PowerDocu styles it does not have, and put the content before its
    /// section properties.
    fn save_with_template(&self, template: &Path, file: &Path) -> Result<()> {
        let mut src = zip::ZipArchive::new(std::fs::File::open(template)?)?;
        let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
        for i in 0..src.len() {
            let mut e = src.by_index(i)?;
            if e.is_dir() {
                continue;
            }
            let mut v = Vec::new();
            std::io::Read::read_to_end(&mut e, &mut v)?;
            parts.push((e.name().to_string(), v));
        }
        let get = |parts: &Vec<(String, Vec<u8>)>, n: &str| {
            parts
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, v)| String::from_utf8_lossy(v).into_owned())
        };
        let doc = get(&parts, "word/document.xml").unwrap_or_default();
        // keep the template's sectPr (page size and margins)
        let sect = doc
            .rfind("<w:sectPr")
            .and_then(|s| {
                doc[s..]
                    .find("</w:sectPr>")
                    .map(|e| doc[s..s + e + 11].to_string())
            })
            .unwrap_or_default();
        let new_doc = match (doc.find("<w:body>"), doc.rfind("</w:body>")) {
            (Some(b), Some(e)) => {
                let existing = &doc[b + 8..e];
                let existing = existing.replace(&sect, "");
                format!(
                    "{}<w:body>{existing}{}{sect}</w:body>{}",
                    add_missing_namespaces(&doc[..b]),
                    self.body,
                    &doc[e + 9..]
                )
            }
            _ => self.document_xml(&sect, ""),
        };
        let mut styles = get(&parts, "word/styles.xml").unwrap_or_else(|| STYLES.to_string());
        for (id, xml) in style_elements(STYLES) {
            if !styles.contains(&format!("w:styleId=\"{id}\""))
                && let Some(p) = styles.rfind("</w:styles>")
            {
                styles.insert_str(p, &xml);
            }
        }
        let mut rels = get(&parts, "word/_rels/document.xml.rels").unwrap_or_else(|| {
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".into()
        });
        let mut add = String::new();
        for r in &self.rels {
            add.push_str(&format!(
                "<Relationship Type=\"{}\" Target=\"{}\"{} Id=\"pd{}\"/>",
                r.kind,
                esc(&r.target),
                if r.external {
                    " TargetMode=\"External\""
                } else {
                    ""
                },
                r.id
            ));
        }
        if let Some(p) = rels.rfind("</Relationships>") {
            rels.insert_str(p, &add);
        }
        // our relationship ids are prefixed so they do not clash
        let mut new_doc = new_doc;
        for r in &self.rels {
            new_doc = new_doc
                .replace(
                    &format!("r:id=\"{}\"", r.id),
                    &format!("r:id=\"pd{}\"", r.id),
                )
                .replace(
                    &format!("r:embed=\"{}\"", r.id),
                    &format!("r:embed=\"pd{}\"", r.id),
                );
        }
        let mut ct = get(&parts, "[Content_Types].xml").unwrap_or_else(|| CONTENT_TYPES.into());
        // a .dotx/.dotm template becomes a document
        ct = ct
            .replace(
                "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
            )
            .replace(
                "application/vnd.ms-word.template.macroEnabledTemplate.main+xml",
                "application/vnd.ms-word.document.macroEnabled.main+xml",
            );
        for (ext, mime) in [("png", "image/png"), ("svg", "image/svg+xml")] {
            if !ct.contains(&format!("Extension=\"{ext}\""))
                && let Some(p) = ct.find("<Default")
            {
                ct.insert_str(
                    p,
                    &format!("<Default Extension=\"{ext}\" ContentType=\"{mime}\"/>"),
                );
            }
        }
        let f = std::fs::File::create(file)?;
        let mut z = zip::ZipWriter::new(f);
        let opt = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in &parts {
            z.start_file(name.as_str(), opt)?;
            match name.as_str() {
                "word/document.xml" => z.write_all(new_doc.as_bytes())?,
                "word/styles.xml" => z.write_all(styles.as_bytes())?,
                "word/_rels/document.xml.rels" => z.write_all(rels.as_bytes())?,
                "[Content_Types].xml" => z.write_all(ct.as_bytes())?,
                _ => z.write_all(data)?,
            }
        }
        if !parts.iter().any(|(n, _)| n == "word/styles.xml") {
            z.start_file("word/styles.xml", opt)?;
            z.write_all(styles.as_bytes())?;
        }
        for (name, data) in &self.media {
            z.start_file(format!("word/media/{name}"), opt)?;
            z.write_all(data)?;
        }
        z.finish()?;
        Ok(())
    }
}

/// Add the namespaces that our content uses to the template's w:document tag.
fn add_missing_namespaces(head: &str) -> String {
    let mut h = head.to_string();
    for (p, ns) in [
        (
            "r",
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
        ),
        (
            "wp",
            "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing",
        ),
        (
            "wp14",
            "http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing",
        ),
    ] {
        if !h.contains(&format!("xmlns:{p}="))
            && let Some(i) = h.find("<w:document")
        {
            let at = i + "<w:document".len();
            h.insert_str(at, &format!(" xmlns:{p}=\"{ns}\""));
        }
    }
    h
}

/// The `<w:style>` elements of a styles.xml, with their ids.
fn style_elements(styles: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = styles;
    while let Some(s) = rest.find("<w:style ") {
        let Some(e) = rest[s..].find("</w:style>") else {
            break;
        };
        let xml = &rest[s..s + e + "</w:style>".len()];
        if let Some(i) = xml.find("w:styleId=\"") {
            let v = &xml[i + 11..];
            if let Some(j) = v.find('"') {
                out.push((v[..j].to_string(), xml.to_string()));
            }
        }
        rest = &rest[s + e..];
    }
    out
}

/// Width and height of a PNG.
pub fn png_size(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 || &data[1..4] != b"PNG" {
        return image::load_from_memory(data)
            .ok()
            .map(|i| (i.width(), i.height()));
    }
    let w = u32::from_be_bytes(data[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(data[20..24].try_into().ok()?);
    Some((w, h))
}

/// Width and height of an SVG in pixels (from width/height, else viewBox).
pub fn svg_size(svg: &str) -> Option<(i64, i64)> {
    let head_end = svg
        .find("<svg")
        .map(|i| i + svg[i..].find('>').unwrap_or(0))?;
    let head = &svg[svg.find("<svg")?..=head_end];
    let attr = |name: &str| -> Option<f64> {
        let k = format!(" {name}=\"");
        let i = head.find(&k)? + k.len();
        let v = &head[i..i + head[i..].find('"')?];
        let num: String = v
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let n: f64 = num.parse().ok()?;
        Some(if v.ends_with("pt") { n * 4.0 / 3.0 } else { n })
    };
    match (attr("width"), attr("height")) {
        (Some(w), Some(h)) => Some((w.round() as i64, h.round() as i64)),
        _ => {
            let k = " viewBox=\"";
            let i = head.find(k)? + k.len();
            let v: Vec<f64> = head[i..i + head[i..].find('"')?]
                .split([' ', ','])
                .filter_map(|x| x.parse().ok())
                .collect();
            (v.len() == 4).then(|| (v[2].round() as i64, v[3].round() as i64))
        }
    }
}

const NAMESPACES: &str = "xmlns:wpc=\"http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" xmlns:o=\"urn:schemas-microsoft-com:office:office\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\" xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:wp14=\"http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:w10=\"urn:schemas-microsoft-com:office:word\" xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" xmlns:w15=\"http://schemas.microsoft.com/office/word/2012/wordml\" xmlns:wpg=\"http://schemas.microsoft.com/office/word/2010/wordprocessingGroup\" xmlns:wpi=\"http://schemas.microsoft.com/office/word/2010/wordprocessingInk\" xmlns:wne=\"http://schemas.microsoft.com/office/word/2006/wordml\" xmlns:wps=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\" mc:Ignorable=\"w14 w15 wp14\"";

const CONTENT_TYPES: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"svg\" ContentType=\"image/svg+xml\"/><Default Extension=\"jpg\" ContentType=\"image/jpeg\"/><Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/><Default Extension=\"gif\" ContentType=\"image/gif\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/><Override PartName=\"/word/settings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml\"/></Types>";

const ROOT_RELS: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"/word/document.xml\" Id=\"rId1\"/></Relationships>";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_valid_package() {
        let dir = std::env::temp_dir().join(format!("pd-docx-{}", std::process::id()));
        let mut d = Docx::new(None);
        d.heading("Title & more", "Heading1");
        let mut t = Table::new();
        t.push(header_row(&[text("A"), text("B")]));
        t.push(row(&[text("x"), run_with_linebreaks("a\nb")]));
        d.table(&t);
        let link = d.hyperlink("site", "https://example.com/?a=1&b=2");
        d.push(&para(match &link {
            E::Link(l) => l,
            _ => "",
        }));
        let f = d.save(&dir.join("test")).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&f).unwrap()).unwrap();
        let mut doc = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/document.xml").unwrap(), &mut doc)
            .unwrap();
        assert!(doc.contains("<w:t>Title &amp; more</w:t>"));
        assert!(doc.contains("<w:rStyle w:val=\"PowerDocuBold\"/>"));
        assert!(roxmltree::Document::parse(&doc).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn md5_is_upper_hex() {
        assert_eq!(md5_hash("abc"), "900150983CD24FB0D6963F7D28E17F72");
    }

    #[test]
    fn svg_size_reads_pt() {
        assert_eq!(
            svg_size("<svg width=\"75pt\" height=\"30pt\" viewBox=\"0 0 75 30\">"),
            Some((100, 40))
        );
    }
}
