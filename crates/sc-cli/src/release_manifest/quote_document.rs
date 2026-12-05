//! A self-contained, printable view of the checked quote data.
use sc_store::Value;
use std::collections::BTreeMap;

type Fields = BTreeMap<String, Value>;

const START: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Factory quote pack</title>
<style>
:root {
    font: 15px/1.5 system-ui, sans-serif;
    color: #14251e;
    background: #edf2ee;
}
body {
    margin: 0;
}
main {
    box-sizing: border-box;
    max-width: 66rem;
    margin: auto;
    padding: clamp(1rem, 4vw, 3rem);
    background: white;
}
header {
    border-bottom: 3px solid #28705a;
    padding-bottom: 1.2rem;
}
h1 {
    font-size: clamp(1.7rem, 4vw, 2.4rem);
    line-height: 1.15;
    margin: 0;
}
h2 {
    font-size: 1.15rem;
    margin: 1.8rem 0 .45rem;
}
p {
    margin: .65rem 0;
}
dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: .2rem 1rem;
    margin: 1rem 0 0;
}
dt {
    font-weight: 650;
}
dd {
    margin: 0;
    overflow-wrap: anywhere;
}
table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
}
th, td {
    text-align: left;
    vertical-align: top;
    padding: .45rem .55rem;
    border-bottom: 1px solid #d5e0d9;
    overflow-wrap: anywhere;
}
th {
    background: #e5eee8;
    color: #244c3c;
}
td {
    white-space: pre-line;
}
footer {
    margin-top: 2rem;
    color: #3d5449;
    overflow-wrap: anywhere;
}
code {
    font-size: .87em;
}
@media print {
    :root {
        font-size: 10pt;
        background: white;
    }
    main {
        padding: 0;
        max-width: none;
    }
    thead {
        display: table-header-group;
    }
    tr {
        break-inside: avoid;
    }
    h2 {
        break-after: avoid;
    }
}
</style>
</head>
<body><main>
"#;

pub(crate) fn render_quote_document(quote: &Fields, digest: &str) -> Result<String, String> {
    let issue = record(quote, "quote_issue")?;
    let design = record(quote, "design_revision")?;
    let order = quote.get("order_quantities");
    let mut out = START.to_owned();
    out.push_str("<header><h1>Factory quote pack</h1>");
    let scope = if order.is_some() {
        "Per-garment specification and order quantities · Unapproved"
    } else {
        "Per garment · Unapproved"
    };
    element(&mut out, "p", scope);
    out.push_str("<dl>");
    for (label, value) in [
        ("Style ID", text(issue, "style_id")?),
        ("Version", text(issue, "version")?),
        ("Issue date", text(issue, "issue_date")?),
        ("Design revision", text(design, "revision")?),
    ] {
        element(&mut out, "dt", label);
        element(&mut out, "dd", value);
    }
    out.push_str("</dl></header>\n");
    if let Some(order) = order {
        order_quantities(fields(order)?, &mut out)?;
    }
    pieces(quote, &mut out)?;
    measurements(record(quote, "points_of_measure")?, &mut out)?;
    seams(record(record(quote, "sewing")?, "seams")?, &mut out)?;
    allowances(record(quote, "seam_allowances")?, &mut out)?;
    notions(record(record(quote, "notions")?, "items")?, &mut out)?;
    out.push_str("<footer><p>Design ID ");
    element(&mut out, "code", text(design, "design")?);
    out.push_str("</p><p>Quote data SHA-256 ");
    element(&mut out, "code", digest);
    out.push_str("</p></footer>\n</main></body></html>\n");
    Ok(out)
}

fn order_quantities(order: &Fields, out: &mut String) -> Result<(), String> {
    table(out, "Order quantities", ["Size", "Garments"]);
    for count in list(member(order, "by_size")?)? {
        let count = fields(count)?;
        row(
            out,
            "td",
            [
                text(count, "size")?,
                &integer(count, "quantity")?.to_string(),
            ],
        );
    }
    out.push_str("</tbody><tfoot>");
    row(
        out,
        "th",
        [
            "Total garments",
            &integer(order, "total_quantity")?.to_string(),
        ],
    );
    out.push_str("</tfoot></table>\n");
    Ok(())
}

fn pieces(quote: &Fields, out: &mut String) -> Result<(), String> {
    table(
        out,
        "Piece inventory",
        ["Piece", "Size", "Cut quantity", "Fabric"],
    );
    for piece in list(member(quote, "pieces")?)? {
        let piece = fields(piece)?;
        let fabric = record(piece, "fabric")?;
        row(
            out,
            "td",
            [
                text(piece, "name")?,
                text(piece, "size")?,
                &integer(piece, "cut_quantity")?.to_string(),
                text(fabric, "name")?,
            ],
        );
    }
    out.push_str("</tbody></table>\n");
    Ok(())
}

fn measurements(chart: &Fields, out: &mut String) -> Result<(), String> {
    table(
        out,
        "Garment targets by size",
        ["Size", "Point of measure", "Target (mm)"],
    );
    for size in list(member(chart, "sizes")?)? {
        let size = fields(size)?;
        let label = text(size, "size")?;
        let targets = record(size, "measurements_um")?;
        for name in targets.keys() {
            row(
                out,
                "td",
                [label, name, &millimetres(integer(targets, name)?)],
            );
        }
    }
    out.push_str("</tbody></table>\n");
    table(
        out,
        "Measurement instructions",
        [
            "Point of measure",
            "Landmarks",
            "Procedure",
            "Tolerance (mm)",
        ],
    );
    for (name, instructions) in record(chart, "instructions")? {
        let instructions = fields(instructions)?;
        let landmarks = list(member(instructions, "landmarks")?)?;
        let names = landmarks
            .iter()
            .map(|name| name.as_text().ok_or("invalid landmark name"))
            .collect::<Result<Vec<_>, _>>()?
            .join(" → ");
        row(
            out,
            "td",
            [
                name,
                &names,
                text(instructions, "procedure")?,
                &millimetres(integer(instructions, "tolerance_um")?),
            ],
        );
    }
    out.push_str("</tbody></table>\n");
    Ok(())
}

fn seams(seams: &Fields, out: &mut String) -> Result<(), String> {
    if seams.is_empty() {
        out.push_str("<h2>Sewing</h2><p>No sewn seams.</p>\n");
        return Ok(());
    }
    table(
        out,
        "Sewing",
        [
            "Seam",
            "Side A",
            "Side B",
            "Stitch type",
            "Stitches per inch",
        ],
    );
    for (name, seam) in seams {
        let seam = fields(seam)?;
        let stitch = record(seam, "stitch")?;
        row(
            out,
            "td",
            [
                name,
                text(seam, "side_a")?,
                text(seam, "side_b")?,
                text(stitch, "type")?,
                text(stitch, "spi")?,
            ],
        );
    }
    out.push_str("</tbody></table>\n");
    Ok(())
}

fn allowances(allowances: &Fields, out: &mut String) -> Result<(), String> {
    table(
        out,
        "Seam allowances",
        ["Piece", "Segment", "Edge", "Width (mm)", "Corner"],
    );
    for (piece, edges) in allowances {
        for edge in list(edges)? {
            let edge = fields(edge)?;
            let name = match member(edge, "edge")? {
                Value::Null => "Unnamed",
                _ => text(edge, "edge")?,
            };
            row(
                out,
                "td",
                [
                    piece,
                    &integer(edge, "segment")?.to_string(),
                    name,
                    &millimetres(integer(edge, "width_um")?),
                    text(edge, "corner")?,
                ],
            );
        }
    }
    out.push_str("</tbody></table>\n");
    Ok(())
}

fn notions(notions: &Fields, out: &mut String) -> Result<(), String> {
    if notions.is_empty() {
        out.push_str("<h2>Notions</h2><p>No placed hardware.</p>\n");
        return Ok(());
    }
    table(out, "Notions", ["Closure", "Notion", "Quantity"]);
    for (name, notion) in notions {
        let notion = fields(notion)?;
        row(
            out,
            "td",
            [
                name,
                &text(notion, "kind")?.replace('_', " "),
                &integer(notion, "quantity")?.to_string(),
            ],
        );
    }
    out.push_str("</tbody></table>\n");
    Ok(())
}

fn table<const N: usize>(out: &mut String, title: &str, headers: [&str; N]) {
    element(out, "h2", title);
    out.push_str("<table><thead>");
    row(out, "th", headers);
    out.push_str("</thead><tbody>\n");
}

fn row<const N: usize>(out: &mut String, tag: &str, cells: [&str; N]) {
    out.push_str("<tr>");
    for cell in cells {
        element(out, tag, cell);
    }
    out.push_str("</tr>\n");
}

fn element(out: &mut String, tag: &str, content: &str) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    for character in content.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(character),
        }
    }
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

fn millimetres(micrometres: i64) -> String {
    let magnitude = micrometres.unsigned_abs();
    let sign = if micrometres < 0 { "-" } else { "" };
    let exact = format!("{sign}{}.{:03}", magnitude / 1000, magnitude % 1000);
    exact.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn fields(value: &Value) -> Result<&Fields, String> {
    value
        .as_object()
        .ok_or_else(|| "quote data needs an object".to_owned())
}

fn list(value: &Value) -> Result<&[Value], String> {
    value
        .as_list()
        .ok_or_else(|| "quote data needs a list".to_owned())
}

fn member<'a>(fields: &'a Fields, key: &str) -> Result<&'a Value, String> {
    fields
        .get(key)
        .ok_or_else(|| format!("the quote is missing {key}"))
}

fn record<'a>(owner: &'a Fields, key: &str) -> Result<&'a Fields, String> {
    fields(member(owner, key)?)
}

fn text<'a>(fields: &'a Fields, key: &str) -> Result<&'a str, String> {
    member(fields, key)?
        .as_text()
        .ok_or_else(|| format!("{key} needs text"))
}

fn integer(fields: &Fields, key: &str) -> Result<i64, String> {
    member(fields, key)?
        .as_int()
        .ok_or_else(|| format!("{key} needs an integer"))
}
