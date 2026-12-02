//! 純差分経路（#950）の合成入力生成・等価検査（ネイティブ／WASI）・規模別測定。

use std::fs::File;
use std::hint::black_box;
use std::io::{BufWriter, Write};
use std::path::Path;

use zumen_acad::AcadLive;
use zumen_base::{Key, Ref};
use zumen_drawing::{
    Affine, Applied, Cell, CellContent, CellFormat, Changes, Dimension, DimensionKind,
    DimensionText, Drawing2D, Edit, Element, Inherit, Label, LayerId, Length, ModelLength,
    ModelPoint, PaperPoint, Placed, Seen, Shape, SpaceId, Style, Table, id, transform,
};

use super::{Current, Outcome, check, probe, record, report, required, same_model};

fn default_style() -> Style {
    Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: None,
        transparency: Inherit::Layer,
    }
}

fn make_linear_dim(layer: LayerId, style_name: &str, dx: f64, dy: f64) -> Element<ModelPoint> {
    let space = SpaceId(0);
    let pt = |x: f64, y: f64| ModelPoint {
        space,
        x: x + dx,
        y: y + dy,
    };
    Element {
        shape: Shape::Dimension(Dimension {
            kind: DimensionKind::Linear {
                first: pt(0.0, 0.0),
                second: pt(10.0, 0.0),
                line: pt(10.0, 5.0),
                rotation: 0.0,
                oblique: 0.0,
            },
            measurement: None,
            label: Label::Measurement,
            text: DimensionText {
                position: Some(pt(5.0, 5.0)),
                moved: false,
                rotation: None,
                attachment: None,
            },
            style: style_name.to_owned(),
            block: None,
        }),
        layer,
        style: default_style(),
        source: Ref::default(),
    }
}

fn make_text_cell(text: &str) -> Cell {
    Cell {
        content: CellContent::Text {
            content: text.to_owned(),
            spans: Vec::new(),
        },
        span: [1, 1],
        covered: false,
        value: None,
        rotation: 0.0,
        format: CellFormat::default(),
    }
}

fn make_table(layer: LayerId, x: f64, y: f64, a: &str, b: &str) -> Element<ModelPoint> {
    let space = SpaceId(0);
    let mlen = |value: f64| Length::Model(ModelLength { space, value });
    Element {
        shape: Shape::Table(Table {
            position: ModelPoint { space, x, y },
            direction: [1.0, 0.0],
            row_heights: vec![mlen(6.0)],
            column_widths: vec![mlen(14.0), mlen(18.0)],
            cells: vec![make_text_cell(a), make_text_cell(b)],
            style: None,
            formats: None,
            drawn: None,
        }),
        layer,
        style: default_style(),
        source: Ref::default(),
    }
}

fn write_bin_tag_str(out: &mut impl Write, code: i16, text: &str) -> std::io::Result<()> {
    out.write_all(&code.to_le_bytes())?;
    out.write_all(text.as_bytes())?;
    out.write_all(&[0])
}

fn write_bin_tag_i16(out: &mut impl Write, code: i16, val: i16) -> std::io::Result<()> {
    out.write_all(&code.to_le_bytes())?;
    out.write_all(&val.to_le_bytes())
}

fn write_bin_tag_i32(out: &mut impl Write, code: i16, val: i32) -> std::io::Result<()> {
    out.write_all(&code.to_le_bytes())?;
    out.write_all(&val.to_le_bytes())
}

fn write_bin_tag_f64(out: &mut impl Write, code: i16, val: f64) -> std::io::Result<()> {
    out.write_all(&code.to_le_bytes())?;
    out.write_all(&val.to_le_bytes())
}

/// ASCII DXF 文字列（code 行・value 行の交互）を 2 バイト幅バイナリ DXF へ書き出す
fn write_ascii_chunk_as_binary(out: &mut impl Write, ascii: &str) -> std::io::Result<()> {
    let mut lines = ascii.lines();
    while let Some(c_line) = lines.next() {
        let Some(v_line) = lines.next() else {
            break;
        };
        let code: i16 = c_line
            .trim()
            .parse()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let trimmed = v_line.trim();
        match code {
            0..=9
            | 100
            | 102
            | 105
            | 300..=309
            | 320..=369
            | 390..=399
            | 410..=419
            | 430..=439
            | 470..=479
            | 999..=1009 => {
                write_bin_tag_str(out, code, v_line)?;
            }
            10..=59 | 110..=149 | 210..=239 | 460..=469 | 1010..=1059 => {
                let v: f64 = trimmed
                    .parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                write_bin_tag_f64(out, code, v)?;
            }
            90..=99 | 420..=429 | 440..=459 | 1071 => {
                let v: i32 = trimmed
                    .parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                write_bin_tag_i32(out, code, v)?;
            }
            290..=299 => {
                let v: u8 = trimmed
                    .parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                out.write_all(&code.to_le_bytes())?;
                out.write_all(&[v])?;
            }
            _ => {
                let v: i16 = trimmed
                    .parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                write_bin_tag_i16(out, code, v)?;
            }
        }
    }
    Ok(())
}

fn rich_prefix(seed_hex: &str) -> String {
    format!(
        concat!(
            "0\nSECTION\n2\nHEADER\n",
            "9\n$ACADVER\n1\nAC1018\n",
            "9\n$DWGCODEPAGE\n3\nANSI_932\n",
            "9\n$INSUNITS\n70\n4\n",
            "9\n$HANDSEED\n5\n{seed}\n",
            "9\n$EXTMIN\n10\n0.0\n20\n0.0\n30\n0.0\n",
            "9\n$EXTMAX\n10\n1000.0\n20\n1000.0\n30\n0.0\n",
            "9\n$PDMODE\n70\n0\n",
            "9\n$PDSIZE\n40\n0.0\n",
            "0\nENDSEC\n",
            "0\nSECTION\n2\nCLASSES\n",
            "0\nCLASS\n1\nARC_DIMENSION\n2\nAcDbArcDimension\n3\nObjectDBX Classes\n90\n0\n91\n0\n280\n0\n281\n1\n",
            "0\nENDSEC\n",
            "0\nSECTION\n2\nTABLES\n",
            "0\nTABLE\n2\nLTYPE\n5\n10\n100\nAcDbSymbolTable\n70\n2\n",
            "0\nLTYPE\n5\n11\n330\n10\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nContinuous\n70\n0\n3\nSolid\n72\n65\n73\n0\n40\n0.0\n",
            "0\nLTYPE\n5\n12\n330\n10\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nDASHED\n70\n0\n3\nDashed\n72\n65\n73\n2\n40\n15.0\n49\n10.0\n74\n0\n49\n-5.0\n74\n0\n",
            "0\nENDTAB\n",
            "0\nTABLE\n2\nLAYER\n5\n20\n100\nAcDbSymbolTable\n70\n2\n",
            "0\nLAYER\n5\n21\n330\n20\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\n0\n70\n0\n62\n7\n6\nContinuous\n",
            "0\nLAYER\n5\n22\n330\n20\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nWALL\n70\n0\n62\n1\n6\nContinuous\n",
            "0\nENDTAB\n",
            "0\nTABLE\n2\nSTYLE\n5\n30\n100\nAcDbSymbolTable\n70\n1\n",
            "0\nSTYLE\n5\n31\n330\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbTextStyleTableRecord\n2\nStandard\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt\n4\n\n",
            "0\nENDTAB\n",
            "0\nTABLE\n2\nDIMSTYLE\n5\n45\n100\nAcDbSymbolTable\n70\n1\n100\nAcDbDimStyleTable\n",
            "0\nDIMSTYLE\n105\n46\n330\n45\n100\nAcDbSymbolTableRecord\n100\nAcDbDimStyleTableRecord\n2\nStandard\n70\n0\n",
            "0\nENDTAB\n",
            "0\nTABLE\n2\nBLOCK_RECORD\n5\n40\n100\nAcDbSymbolTable\n70\n3\n",
            "0\nBLOCK_RECORD\n5\n41\n330\n40\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n",
            "0\nBLOCK_RECORD\n5\n42\n330\n40\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Paper_Space\n",
            "0\nBLOCK_RECORD\n5\n43\n330\n40\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nMARK\n",
            "0\nENDTAB\n",
            "0\nENDSEC\n",
            "0\nSECTION\n2\nBLOCKS\n",
            "0\nBLOCK\n5\n50\n330\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n*Model_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Model_Space\n1\n\n",
            "0\nENDBLK\n5\n51\n330\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n",
            "0\nBLOCK\n5\n52\n330\n42\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbBlockBegin\n2\n*Paper_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Paper_Space\n1\n\n",
            "0\nENDBLK\n5\n53\n330\n42\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbBlockEnd\n",
            "0\nBLOCK\n5\n54\n330\n43\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nMARK\n70\n2\n10\n0.0\n20\n0.0\n30\n0.0\n3\nMARK\n1\n\n",
            "0\nCIRCLE\n5\n55\n330\n43\n100\nAcDbEntity\n8\n0\n100\nAcDbCircle\n10\n0.0\n20\n0.0\n30\n0.0\n40\n5.0\n",
            "0\nATTDEF\n5\n56\n330\n43\n100\nAcDbEntity\n8\n0\n100\nAcDbText\n10\n1.0\n20\n1.0\n30\n0.0\n40\n2.5\n1\nDEF\n100\nAcDbAttributeDefinition\n3\nPrompt\n2\nCODE\n70\n0\n",
            "0\nENDBLK\n5\n57\n330\n43\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n",
            "0\nENDSEC\n",
            "0\nSECTION\n2\nENTITIES\n",
            "0\nINSERT\n5\n106\n330\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n66\n1\n2\nMARK\n10\n60.0\n20\n60.0\n30\n0.0\n",
            "0\nATTRIB\n5\n107\n330\n106\n100\nAcDbEntity\n8\n0\n100\nAcDbText\n10\n61.0\n20\n61.0\n30\n0.0\n40\n2.5\n1\nA-01\n100\nAcDbAttribute\n2\nCODE\n70\n0\n",
            "0\nSEQEND\n5\n108\n330\n106\n100\nAcDbEntity\n8\n0\n",
            "0\nLINE\n5\n140\n330\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n39\n5.0\n10\n0.0\n20\n0.0\n30\n0.0\n11\n10.0\n21\n0.0\n31\n0.0\n1001\nZUMEN_TEST\n1011\n3.0\n1021\n4.0\n1031\n0.0\n",
            "0\nLINE\n5\n130\n330\n42\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbLine\n10\n10.0\n20\n10.0\n30\n0.0\n11\n40.0\n21\n50.0\n31\n0.0\n",
            "0\nCIRCLE\n5\n131\n330\n42\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbCircle\n10\n25.0\n20\n30.0\n30\n0.0\n40\n8.0\n",
        ),
        seed = seed_hex,
    )
}

const RICH_SUFFIX: &str = concat!(
    "0\nENDSEC\n",
    "0\nSECTION\n2\nOBJECTS\n",
    "0\nDICTIONARY\n5\nC\n330\n0\n100\nAcDbDictionary\n281\n1\n",
    "0\nENDSEC\n",
    "0\nEOF\n",
);

const IMPLICIT_PREFIX: &str = concat!(
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n",
    "0\nSECTION\n2\nBLOCKS\n",
    "0\nBLOCK\n5\n20\n8\n0\n2\nBLK_IMP\n70\n0\n10\n0.0\n20\n0.0\n",
    "0\nLINE\n5\n21\n8\nBLK_ONLY\n6\nBLK_LT\n10\n0.0\n20\n0.0\n11\n4.0\n21\n0.0\n",
    "0\nENDBLK\n5\n22\n8\n0\n",
    "0\nENDSEC\n",
    "0\nSECTION\n2\nENTITIES\n",
    "0\nLINE\n5\n31\n67\n1\n8\nPAP_ONLY\n6\nPAP_LT\n10\n0.0\n20\n0.0\n11\n8.0\n21\n0.0\n",
);

const IMPLICIT_SUFFIX: &str = "0\nENDSEC\n0\nEOF\n";

fn write_rich_ascii(path: &Path, count: usize) -> Result<(), String> {
    let first_handle: u64 = 0x1000;
    let seed = format!("{:X}", first_handle + count as u64 + 16);
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    w.write_all(rich_prefix(&seed).as_bytes())
        .map_err(|e| e.to_string())?;
    for i in 0..count {
        let x = (i % 1000) as f64;
        let y = (i / 1000) as f64;
        writeln!(
            w,
            "0\nLINE\n5\n{:X}\n330\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n{x}\n20\n{y}\n30\n0.0\n11\n{}\n21\n{}\n31\n0.0",
            first_handle + i as u64,
            x + 0.4,
            y + 0.4
        )
        .map_err(|e| e.to_string())?;
    }
    w.write_all(RICH_SUFFIX.as_bytes())
        .map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

fn write_rich_binary(path: &Path, count: usize) -> Result<(), String> {
    let first_handle: u64 = 0x1000;
    let seed = format!("{:X}", first_handle + count as u64 + 16);
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    w.write_all(b"AutoCAD Binary DXF\r\n\x1a\0")
        .map_err(|e| e.to_string())?;
    write_ascii_chunk_as_binary(&mut w, &rich_prefix(&seed)).map_err(|e| e.to_string())?;
    let mut hbuf = String::with_capacity(16);
    for i in 0..count {
        use std::fmt::Write as _;
        hbuf.clear();
        let _ = write!(&mut hbuf, "{:X}", first_handle + i as u64);
        let x = (i % 1000) as f64;
        let y = (i / 1000) as f64;
        write_bin_tag_str(&mut w, 0, "LINE").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 5, &hbuf).map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 330, "41").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 100, "AcDbEntity").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 8, "0").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 100, "AcDbLine").map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 10, x).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 20, y).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 30, 0.0).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 11, x + 0.4).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 21, y + 0.4).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 31, 0.0).map_err(|e| e.to_string())?;
    }
    write_ascii_chunk_as_binary(&mut w, RICH_SUFFIX).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

fn write_implicit_ascii(path: &Path, count: usize) -> Result<(), String> {
    let first_handle: u64 = 0x1000;
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    w.write_all(IMPLICIT_PREFIX.as_bytes())
        .map_err(|e| e.to_string())?;
    for i in 0..count {
        let x = (i % 1000) as f64;
        let y = (i / 1000) as f64;
        writeln!(
            w,
            "0\nLINE\n5\n{:X}\n8\nMOD_A\n6\nMOD_LT\n10\n{x}\n20\n{y}\n11\n{}\n21\n{}",
            first_handle + i as u64,
            x + 0.4,
            y + 0.4
        )
        .map_err(|e| e.to_string())?;
    }
    w.write_all(IMPLICIT_SUFFIX.as_bytes())
        .map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

fn write_implicit_binary(path: &Path, count: usize) -> Result<(), String> {
    let first_handle: u64 = 0x1000;
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    w.write_all(b"AutoCAD Binary DXF\r\n\x1a\0")
        .map_err(|e| e.to_string())?;
    write_ascii_chunk_as_binary(&mut w, IMPLICIT_PREFIX).map_err(|e| e.to_string())?;
    let mut hbuf = String::with_capacity(16);
    for i in 0..count {
        use std::fmt::Write as _;
        hbuf.clear();
        let _ = write!(&mut hbuf, "{:X}", first_handle + i as u64);
        let x = (i % 1000) as f64;
        let y = (i / 1000) as f64;
        write_bin_tag_str(&mut w, 0, "LINE").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 5, &hbuf).map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 8, "MOD_A").map_err(|e| e.to_string())?;
        write_bin_tag_str(&mut w, 6, "MOD_LT").map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 10, x).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 20, y).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 11, x + 0.4).map_err(|e| e.to_string())?;
        write_bin_tag_f64(&mut w, 21, y + 0.4).map_err(|e| e.to_string())?;
    }
    write_ascii_chunk_as_binary(&mut w, IMPLICIT_SUFFIX).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

pub(super) fn generate(out_dir: &Path, counts: &[usize]) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    for &count in counts {
        let rich_a = out_dir.join(format!("rich-ascii-{count}.dxf"));
        write_rich_ascii(&rich_a, count)?;
        println!("generated\t{}", rich_a.display());
        let rich_b = out_dir.join(format!("rich-binary-{count}.dxf"));
        write_rich_binary(&rich_b, count)?;
        println!("generated\t{}", rich_b.display());
        let imp_a = out_dir.join(format!("implicit-ascii-{count}.dxf"));
        write_implicit_ascii(&imp_a, count)?;
        println!("generated\t{}", imp_a.display());
        if count <= 100_000 {
            let imp_b = out_dir.join(format!("implicit-binary-{count}.dxf"));
            write_implicit_binary(&imp_b, count)?;
            println!("generated\t{}", imp_b.display());
        }
    }
    Ok(())
}

fn find_model_seen_by_handle(
    drawing: &Drawing2D,
    handle: u64,
) -> Option<(Seen, Element<ModelPoint>)> {
    let mut found = None;
    let _ = id::each_element(drawing, |_, name, item| {
        if found.is_none()
            && name.starts_with("space/0/")
            && let id::Found::Model(el) = item
            && el.source.key() == Some(Key::Handle(handle))
        {
            found = Some((
                Seen {
                    id: name,
                    hash: item.hash(),
                },
                el.clone(),
            ));
        }
        Ok::<(), ()>(())
    });
    found
}

fn find_first_sheet_place(drawing: &Drawing2D) -> Option<(String, zumen_drawing::SheetId)> {
    let sheet = drawing.sheets.first()?;
    let place = match &sheet.name {
        Some(name) if !name.is_empty() => format!("sheet/{name}"),
        _ => format!("sheet/{}", sheet.id.0),
    };
    Some((place, sheet.id))
}

#[allow(clippy::too_many_arguments)]
fn run_step(
    extension: &str,
    label: &str,
    changes: &Changes,
    current: &mut Current,
    live: &mut AcadLive,
    decoded: u64,
    evidence: Option<&Path>,
    failures: &mut usize,
) -> Result<Vec<Applied>, String> {
    let expected = probe(decoded, |cx| current.apply(changes, cx));
    let mut rereads = false;
    let actual = probe(decoded, |cx| {
        let (res, r) = live.apply_rereading(changes, cx);
        rereads = r;
        res.map(|applied| Outcome {
            applied,
            header_changed: None,
        })
    });
    check(&format!("{label}.pure_diff"), !rereads, failures);
    check(
        &format!("{label}.apply"),
        actual.result == expected.result,
        failures,
    );
    check(
        &format!("{label}.apply_diagnostics"),
        actual.diagnostics == expected.diagnostics,
        failures,
    );
    let _ = required(actual, &format!("{label}.live.apply"))?;
    let expected_out = required(expected, &format!("{label}.current.apply"))?;

    let held = probe(decoded, |cx| live.drawing(cx));
    let expected_model = probe(decoded, |cx| current.drawing(cx));
    same_model(&format!("{label}.held"), &held, &expected_model, failures);

    let saved = required(
        probe(decoded, |cx| live.save(cx)),
        &format!("{label}.live.save"),
    )?;
    record(evidence, label, &saved, &held)?;
    let reference = required(
        probe(decoded, |cx| current.save(cx)),
        &format!("{label}.current.save"),
    )?;
    check(&format!("{label}.save"), saved == reference, failures);
    let reread = required(
        probe(decoded, |cx| Current::open(extension, &saved, cx)),
        &format!("{label}.reread.open"),
    )?;
    let reread = probe(decoded, |cx| reread.drawing(cx));
    same_model(&format!("{label}.reread"), &held, &reread, failures);
    Ok(expected_out.applied)
}

pub(super) fn compare(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    decoded: u64,
    evidence: Option<&Path>,
) -> Result<(), String> {
    if !matches!(extension, "dxf" | "dwg") {
        return Err("pure-diff シナリオは dxf / dwg に対応".to_owned());
    }
    let mut failures = 0usize;
    let mut current = required(
        probe(decoded, |cx| Current::open(extension, bytes, cx)),
        "current.open",
    )?;
    let mut live = required(
        probe(decoded, |cx| {
            AcadLive::open_with_threads(bytes, threads, cx)
        }),
        "live.open",
    )?;
    let before = probe(decoded, |cx| live.drawing(cx));
    let expected_before = probe(decoded, |cx| current.drawing(cx));
    same_model("initial", &before, &expected_before, &mut failures);
    let initial_save = required(probe(decoded, |cx| live.save(cx)), "initial.save")?;
    check("initial.bytes", initial_save == bytes, &mut failures);
    record(evidence, "initial", &initial_save, &before)?;

    let init_model = expected_before
        .result
        .as_ref()
        .map_err(|e| format!("drawing: {e:?}"))?
        .clone();
    drop(expected_before);

    let mut step_count = 0usize;
    let mut do_step = |label: &str,
                       edits: Vec<Edit>,
                       current: &mut Current,
                       live: &mut AcadLive|
     -> Result<Vec<Applied>, String> {
        let changes = Changes {
            document: None,
            edits,
        };
        let out = run_step(
            extension,
            label,
            &changes,
            current,
            live,
            decoded,
            evidence,
            &mut failures,
        )?;
        step_count += 1;
        Ok(out)
    };

    let is_implicit = init_model.text_styles.is_empty()
        && init_model.dimension_styles.is_empty()
        && init_model.layers.iter().any(|l| l.name == "MOD_A");

    if is_implicit {
        let mut el = init_model.spaces[0]
            .elements
            .first()
            .ok_or("暗黙図面にモデル要素がない")?
            .clone();
        el.layer = LayerId(u32::MAX);
        // 既存の画層 "0" がないので、表にない "0" を指す層 ID は使わず、新しい層 0 は
        // ブロック専用の暗黙画層（BLK_ONLY）・暗黙線種（BLK_LT）を指す要素をモデル空間へ追加し、
        // ペーパー空間専用の暗黙画層・線種（PAP_ONLY / PAP_LT）と順序を入れ替えて ID を動かす
        let blk_layer = init_model
            .layers
            .iter()
            .find(|l| l.name == "BLK_ONLY")
            .ok_or("暗黙図面に BLK_ONLY 画層がない")?;
        el.layer = blk_layer.id;
        if let Some(blk_lt) = init_model.line_types.iter().find(|l| l.name == "BLK_LT") {
            el.style.line_type = Inherit::Own(blk_lt.id);
        }
        let added = do_step(
            "implicit_add_block_layer",
            vec![Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(el)),
            }],
            &mut current,
            &mut live,
        )?;
        let ap = added.first().ok_or("追加結果がない")?;
        let target = Seen {
            id: ap.id.clone().ok_or("id")?,
            hash: ap.hash.ok_or("hash")?,
        };
        do_step(
            "implicit_remove_added",
            vec![Edit::Remove { target }],
            &mut current,
            &mut live,
        )?;
    } else {
        let can_apply = |cur: &Current, edits: &[Edit]| -> Result<bool, String> {
            let probe_changes = Changes {
                document: None,
                edits: edits.to_vec(),
            };
            let mut test_cur = required(
                probe(decoded, |cx| {
                    let s = cur.save(cx)?;
                    Current::open(extension, &s, cx)
                }),
                "probe.copy",
            )?;
            Ok(probe(decoded, |cx| test_cur.apply(&probe_changes, cx))
                .result
                .is_ok())
        };

        // 1. 表（LAYER・LTYPE・STYLE・DIMSTYLE）
        if let Some(base_layer) = init_model.layers.first() {
            let mut l = base_layer.clone();
            l.name = "PD_LAYER".to_owned();
            let add_edits = vec![Edit::AddLayer {
                layer: Box::new(l.clone()),
            }];
            if can_apply(&current, &add_edits)? {
                let ap = do_step("layer_add", add_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("layer_add")?;
                let seen = Seen {
                    id: ap.id.clone().ok_or("id")?,
                    hash: ap.hash.ok_or("hash")?,
                };
                l.name = "PD_LAYER_REN".to_owned();
                let ap = do_step(
                    "layer_replace",
                    vec![Edit::ReplaceLayer {
                        target: seen,
                        layer: Box::new(l),
                    }],
                    &mut current,
                    &mut live,
                )?;
                let ap = ap.first().ok_or("layer_replace")?;
                let seen = Seen {
                    id: ap.id.clone().ok_or("id")?,
                    hash: ap.hash.ok_or("hash")?,
                };
                do_step(
                    "layer_remove",
                    vec![Edit::RemoveLayer { target: seen }],
                    &mut current,
                    &mut live,
                )?;
            }
        }
        if let Some(base_lt) = init_model.line_types.first() {
            let mut lt = base_lt.clone();
            lt.name = "PD_LTYPE".to_owned();
            let add_edits = vec![Edit::AddLineType {
                line_type: Box::new(lt),
            }];
            if can_apply(&current, &add_edits)? {
                let ap = do_step("ltype_add", add_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("ltype_add")?;
                do_step(
                    "ltype_remove",
                    vec![Edit::RemoveLineType {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }
        if let Some(base_ts) = init_model.text_styles.first() {
            let mut ts = base_ts.clone();
            ts.name = "PD_STYLE".to_owned();
            let add_edits = vec![Edit::AddTextStyle {
                style: Box::new(ts),
            }];
            if can_apply(&current, &add_edits)? {
                let ap = do_step("style_add", add_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("style_add")?;
                do_step(
                    "style_remove",
                    vec![Edit::RemoveTextStyle {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }
        if let Some(base_ds) = init_model.dimension_styles.first() {
            let mut ds = base_ds.clone();
            ds.name = "PD_DIMSTYLE".to_owned();
            let add_edits = vec![Edit::AddDimensionStyle {
                style: Box::new(ds),
            }];
            if can_apply(&current, &add_edits)? {
                let ap = do_step("dimstyle_add", add_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("dimstyle_add")?;
                do_step(
                    "dimstyle_remove",
                    vec![Edit::RemoveDimensionStyle {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }

        // 2. ペーパー空間の追加・移動・削除
        if let Some((sheet_place, sheet_id)) = find_first_sheet_place(&init_model) {
            let p_el = Element {
                shape: Shape::Line {
                    start: PaperPoint {
                        sheet: sheet_id,
                        x: 12.0,
                        y: 14.0,
                    },
                    end: PaperPoint {
                        sheet: sheet_id,
                        x: 42.0,
                        y: 34.0,
                    },
                },
                layer: init_model.layers[0].id,
                style: default_style(),
                source: Ref::default(),
            };
            let add_edits = vec![Edit::Add {
                place: sheet_place,
                element: Box::new(Placed::Paper(p_el)),
            }];
            if can_apply(&current, &add_edits)? {
                let ap = do_step("paper_add", add_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("paper_add")?;
                let ap = do_step(
                    "paper_transform",
                    vec![Edit::Transform {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                        transform: Affine::translation(3.0, -2.0),
                    }],
                    &mut current,
                    &mut live,
                )?;
                let ap = ap.first().ok_or("paper_transform")?;
                do_step(
                    "paper_remove",
                    vec![Edit::Remove {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }

        // 3. 属性つき INSERT・拡張情報（XDATA/厚さ）
        let cur_model = required(probe(decoded, |cx| current.drawing(cx)), "cur.drawing")?;
        if let Some((seen, mut ins)) = find_model_seen_by_handle(&cur_model, 0x106) {
            let ap = do_step(
                "attrib_insert_transform",
                vec![Edit::Transform {
                    target: seen,
                    transform: Affine::translation(2.5, -1.5),
                }],
                &mut current,
                &mut live,
            )?;
            let ap = ap.first().ok_or("attrib_insert_transform")?;
            let cur_after = required(probe(decoded, |cx| current.drawing(cx)), "cur.drawing")?;
            if let Some((_, updated_ins)) = find_model_seen_by_handle(&cur_after, 0x106) {
                ins = updated_ins;
            }
            if let Shape::Symbol(sym) = &mut ins.shape
                && let Some(attr) = sym.attributes.first_mut()
            {
                attr.text.content = "PD-99".to_owned();
            }
            do_step(
                "attrib_insert_replace",
                vec![Edit::Replace {
                    target: Seen {
                        id: ap.id.clone().ok_or("id")?,
                        hash: ap.hash.ok_or("hash")?,
                    },
                    element: Box::new(Placed::Model(ins)),
                }],
                &mut current,
                &mut live,
            )?;
        }
        if let Some((seen, _)) = find_model_seen_by_handle(&cur_model, 0x140) {
            do_step(
                "xdata_thickness_transform",
                vec![Edit::Transform {
                    target: seen,
                    transform: Affine::translation(4.0, 2.0),
                }],
                &mut current,
                &mut live,
            )?;
        }

        // 4. 寸法（DIMENSION）の追加・変換・置き換え
        if let Some(ds) = init_model.dimension_styles.first() {
            let dim_el = make_linear_dim(init_model.layers[0].id, &ds.name, 0.0, 0.0);
            let probe_add = Changes {
                document: None,
                edits: vec![Edit::Add {
                    place: "space/0".to_owned(),
                    element: Box::new(Placed::Model(dim_el.clone())),
                }],
            };
            let mut test_cur = required(
                probe(decoded, |cx| {
                    let s = current.save(cx)?;
                    Current::open(extension, &s, cx)
                }),
                "probe.dim",
            )?;
            if probe(decoded, |cx| test_cur.apply(&probe_add, cx))
                .result
                .is_ok()
            {
                let ap = do_step("dim_add", probe_add.edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("dim_add")?;
                let ap = do_step(
                    "dim_transform",
                    vec![Edit::Transform {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                        transform: Affine::translation(2.0, 3.0),
                    }],
                    &mut current,
                    &mut live,
                )?;
                let ap = ap.first().ok_or("dim_transform")?;
                let m = required(probe(decoded, |cx| current.drawing(cx)), "dim.drawing")?;
                let mut repl = m.spaces[0].elements.last().ok_or("dim last")?.clone();
                if let Shape::Dimension(d) = &mut repl.shape {
                    d.label = Label::Override {
                        content: "42".to_owned(),
                        spans: Vec::new(),
                    };
                }
                do_step(
                    "dim_replace",
                    vec![Edit::Replace {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                        element: Box::new(Placed::Model(repl)),
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }

        // 5. 表（ACAD_TABLE）の追加・変換・置き換え・（DXF なら）削除
        let tbl_el = make_table(init_model.layers[0].id, 20.0, 10.0, "C1", "C2");
        let probe_tbl = Changes {
            document: None,
            edits: vec![Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(tbl_el)),
            }],
        };
        let mut test_cur = required(
            probe(decoded, |cx| {
                let s = current.save(cx)?;
                Current::open(extension, &s, cx)
            }),
            "probe.table",
        )?;
        if probe(decoded, |cx| test_cur.apply(&probe_tbl, cx))
            .result
            .is_ok()
        {
            let ap = do_step("table_add", probe_tbl.edits, &mut current, &mut live)?;
            let ap = ap.first().ok_or("table_add")?;
            let ap = do_step(
                "table_transform",
                vec![Edit::Transform {
                    target: Seen {
                        id: ap.id.clone().ok_or("id")?,
                        hash: ap.hash.ok_or("hash")?,
                    },
                    transform: Affine::translation(3.0, -1.0),
                }],
                &mut current,
                &mut live,
            )?;
            let ap = ap.first().ok_or("table_transform")?;
            let m = required(probe(decoded, |cx| current.drawing(cx)), "tbl.drawing")?;
            let mut repl = m.spaces[0].elements.last().ok_or("table last")?.clone();
            if let Shape::Table(t) = &mut repl.shape {
                t.cells[0].content = CellContent::Text {
                    content: "EDITED".to_owned(),
                    spans: Vec::new(),
                };
                t.cells[0].value = None;
            }
            let ap = do_step(
                "table_replace",
                vec![Edit::Replace {
                    target: Seen {
                        id: ap.id.clone().ok_or("id")?,
                        hash: ap.hash.ok_or("hash")?,
                    },
                    element: Box::new(Placed::Model(repl)),
                }],
                &mut current,
                &mut live,
            )?;
            if extension == "dxf" {
                let ap = ap.first().ok_or("table_replace")?;
                do_step(
                    "table_remove",
                    vec![Edit::Remove {
                        target: Seen {
                            id: ap.id.clone().ok_or("id")?,
                            hash: ap.hash.ok_or("hash")?,
                        },
                    }],
                    &mut current,
                    &mut live,
                )?;
            }
        }
        // 4b. 既存寸法（DIMENSION）があれば変換・置き換え（dim-dstyle-r2018.dwg など）
        let cur_model_dim = required(probe(decoded, |cx| current.drawing(cx)), "dim.cur")?;
        let mut found_dim = None;
        let _ = id::each_element(&cur_model_dim, |_, name, item| {
            if found_dim.is_none()
                && name.starts_with("space/0/")
                && let id::Found::Model(el) = item
                && matches!(el.shape, Shape::Dimension(_))
            {
                found_dim = Some((
                    Seen {
                        id: name,
                        hash: item.hash(),
                    },
                    el.clone(),
                ));
            }
            Ok::<(), ()>(())
        });
        if let Some((dim_seen, mut dim_el)) = found_dim {
            let tr_edits = vec![Edit::Transform {
                target: dim_seen,
                transform: Affine::translation(2.0, 3.0),
            }];
            if can_apply(&current, &tr_edits)? {
                let ap = do_step("existing_dim_transform", tr_edits, &mut current, &mut live)?;
                let ap = ap.first().ok_or("existing_dim_transform")?;
                if let Some(moved_shape) =
                    transform::transform(&dim_el.shape, &Affine::translation(2.0, 3.0))
                {
                    dim_el.shape = moved_shape;
                }
                if let Shape::Dimension(d) = &mut dim_el.shape {
                    d.label = Label::Override {
                        content: "77".to_owned(),
                        spans: Vec::new(),
                    };
                }
                let repl_edits = vec![Edit::Replace {
                    target: Seen {
                        id: ap.id.clone().ok_or("id")?,
                        hash: ap.hash.ok_or("hash")?,
                    },
                    element: Box::new(Placed::Model(dim_el)),
                }];
                if can_apply(&current, &repl_edits)? {
                    do_step("existing_dim_replace", repl_edits, &mut current, &mut live)?;
                }
            }
        }

        // 5b. 既存表（ACAD_TABLE）があれば変換・置き換え（table-r2018.dwg など）
        let cur_model_tbl = required(probe(decoded, |cx| current.drawing(cx)), "tbl.cur")?;
        let mut found_tbl = None;
        let _ = id::each_element(&cur_model_tbl, |_, name, item| {
            if found_tbl.is_none()
                && name.starts_with("space/0/")
                && let id::Found::Model(el) = item
                && matches!(el.shape, Shape::Table(_))
            {
                found_tbl = Some((
                    Seen {
                        id: name,
                        hash: item.hash(),
                    },
                    el.clone(),
                ));
            }
            Ok::<(), ()>(())
        });
        if let Some((tbl_seen, mut tbl_el)) = found_tbl {
            let tr_edits = vec![Edit::Transform {
                target: tbl_seen,
                transform: Affine::translation(3.0, -1.0),
            }];
            if can_apply(&current, &tr_edits)? {
                let ap = do_step(
                    "existing_table_transform",
                    tr_edits,
                    &mut current,
                    &mut live,
                )?;
                let ap = ap.first().ok_or("existing_table_transform")?;
                if let Some(moved_shape) =
                    transform::transform(&tbl_el.shape, &Affine::translation(3.0, -1.0))
                {
                    tbl_el.shape = moved_shape;
                }
                if let Shape::Table(t) = &mut tbl_el.shape
                    && let Some(cell) = t.cells.first_mut()
                {
                    cell.content = CellContent::Text {
                        content: "EDITED".to_owned(),
                        spans: Vec::new(),
                    };
                    cell.value = None;
                }
                let repl_edits = vec![Edit::Replace {
                    target: Seen {
                        id: ap.id.clone().ok_or("id")?,
                        hash: ap.hash.ok_or("hash")?,
                    },
                    element: Box::new(Placed::Model(tbl_el)),
                }];
                if can_apply(&current, &repl_edits)? {
                    do_step(
                        "existing_table_replace",
                        repl_edits,
                        &mut current,
                        &mut live,
                    )?;
                }
            }
        }
    }

    if step_count == 0 {
        return Err("純差分ステップが 1 件も実行されなかった".to_owned());
    }

    let after_save = required(probe(decoded, |cx| live.save(cx)), "after.save")?;
    let after_model = probe(decoded, |cx| live.drawing(cx));
    for _ in 0..step_count {
        check(
            "undo.changed",
            required(probe(decoded, |cx| live.undo(cx)), "undo")?,
            &mut failures,
        );
    }
    let undone = probe(decoded, |cx| live.drawing(cx));
    let undone_save = required(probe(decoded, |cx| live.save(cx)), "undo.save")?;
    record(evidence, "undo", &undone_save, &undone)?;
    same_model("undo", &undone, &before, &mut failures);
    check("undo.save", undone_save == initial_save, &mut failures);

    for _ in 0..step_count {
        check(
            "redo.changed",
            required(probe(decoded, |cx| live.redo(cx)), "redo")?,
            &mut failures,
        );
    }
    let redone = probe(decoded, |cx| live.drawing(cx));
    let redone_save = required(probe(decoded, |cx| live.save(cx)), "redo.save")?;
    record(evidence, "redo", &redone_save, &redone)?;
    same_model("redo", &redone, &after_model, &mut failures);
    check("redo.save", redone_save == after_save, &mut failures);

    if failures == 0 {
        Ok(())
    } else {
        Err(format!("pure-diff 等価の検査 {failures} 件が不一致"))
    }
}

fn bench_op(
    live: &mut AcadLive,
    name: &str,
    changes: &Changes,
    runs: usize,
    decoded: u64,
) -> Result<(), String> {
    measure_edit(live, name, changes, runs, decoded, true)
}

fn measure_edit(
    live: &mut AcadLive,
    name: &str,
    changes: &Changes,
    runs: usize,
    decoded: u64,
    require_diff: bool,
) -> Result<(), String> {
    let mut commits = Vec::with_capacity(runs);
    let mut undos = Vec::with_capacity(runs);
    let mut reread_count = 0;
    let mut rejected = 0;
    for _ in 0..runs {
        let mut rereads = false;
        let edited = probe(decoded, |cx| {
            let (res, r) = live.apply_rereading(changes, cx);
            rereads = r;
            res
        });
        commits.push(edited.micros);
        reread_count += usize::from(rereads);
        if !require_diff && matches!(edited.result, Err(zumen_sdk::Error::Rejected)) {
            rejected += 1;
            continue;
        }
        let applied = required(edited, &format!("{name}.commit"))?;
        if require_diff && rereads {
            return Err(format!("{name}: 全体再構築（rereads=true）に落ちた"));
        }
        black_box(applied);
        let undone = probe(decoded, |cx| live.undo(cx));
        undos.push(undone.micros);
        if !required(undone, &format!("{name}.undo"))? {
            return Err(format!("{name}: 取り消し履歴がない"));
        }
    }
    let operation = if require_diff { "commit" } else { "apply" };
    report(&format!("{name}.{operation}"), &mut commits);
    if !undos.is_empty() {
        report(&format!("{name}.undo"), &mut undos);
    }
    if !require_diff {
        println!("rereads\t{name}\t{reread_count}\truns={runs}\trejected={rejected}");
    }
    Ok(())
}

/// 操作を単独で当てて取り消し、全体を読み直した回数と時間を数える。
pub(super) fn measure_rereads(
    bytes: &[u8],
    threads: usize,
    runs: usize,
    decoded: u64,
    symbol: bool,
) -> Result<(), String> {
    use zumen_drawing::{Axes, Hash, ModelSpace, SymbolDefinition, SymbolKey};
    let mut live = required(
        probe(decoded, |cx| {
            AcadLive::open_with_threads(bytes, threads, cx)
        }),
        "open",
    )?;
    let drawing = required(probe(decoded, |cx| live.drawing(cx)), "drawing")?;
    let space = drawing.spaces.first().ok_or("モデル空間がない")?;
    let mut run = |op, edit, document| {
        measure_edit(
            &mut live,
            op,
            &Changes {
                edits: vec![edit],
                document,
            },
            runs,
            decoded,
            false,
        )
    };
    if symbol {
        let point = |x, y| ModelPoint {
            space: space.id,
            x,
            y,
        };
        let symbol = SymbolDefinition {
            key: SymbolKey {
                namespace: "dxf.block".into(),
                name: "BENCH_963".into(),
            },
            space: ModelSpace {
                id: space.id,
                unit: space.unit,
                axes: Axes::EastNorth,
                elements: vec![Element {
                    source: Ref::default(),
                    layer: drawing.layers.first().ok_or("画層がない")?.id,
                    style: default_style(),
                    shape: Shape::Line {
                        start: point(0.0, 0.0),
                        end: point(4.0, 0.0),
                    },
                }],
                order: vec![0],
            },
            base: None,
            attributes: vec![],
            anonymous: false,
            external: None,
            source: Ref::default(),
        };
        return run(
            "symbol.add",
            Edit::AddSymbol {
                symbol: Box::new(symbol),
            },
            None,
        );
    }
    let place = id::space(space.id);
    let mut namer = id::Namer::new(&place);
    let mut lines = space.elements.iter().enumerate().filter_map(|(i, el)| {
        let name = namer.name(i, el);
        matches!(el.shape, Shape::Line { .. }).then_some((el, name))
    });
    let (first, first_name) = lines.next().ok_or("モデル空間に線がない")?;
    let (last, last_name) = lines.last().unwrap_or((first, first_name));
    let first_seen = Seen {
        id: namer.id(first_name),
        hash: Hash::element(first),
    };
    let last_seen = Seen {
        id: namer.id(last_name),
        hash: Hash::element(last),
    };
    let move_first = Edit::Transform {
        target: first_seen.clone(),
        transform: Affine::translation(1.0, 1.0),
    };
    run("line.transform", move_first.clone(), None)?;
    run(
        "line.add",
        Edit::Add {
            place,
            element: Box::new(Placed::Model(first.clone())),
        },
        None,
    )?;
    run(
        "line.remove_first",
        Edit::Remove { target: first_seen },
        None,
    )?;
    run("line.remove_last", Edit::Remove { target: last_seen }, None)?;
    run(
        "line.transform_with_hash",
        move_first,
        Some(Hash::document(bytes)),
    )
}

fn find_layer_seen(drawing: &Drawing2D, name: &str) -> Option<(Seen, zumen_drawing::Layer)> {
    let layer = drawing
        .layers
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(name))?;
    let id = match layer.source.key() {
        Some(Key::Handle(h)) => format!("layer/h{h:X}"),
        _ => format!("layer/{}", layer.id.0),
    };
    Some((
        Seen {
            id,
            hash: zumen_drawing::Hash::layer(layer),
        },
        layer.clone(),
    ))
}

fn find_ltype_seen(drawing: &Drawing2D, name: &str) -> Option<(Seen, zumen_drawing::LineType)> {
    let lt = drawing
        .line_types
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(name))?;
    let id = match lt.source.key() {
        Some(Key::Handle(h)) => format!("line-type/h{h:X}"),
        _ => format!("line-type/{}", lt.id.0),
    };
    Some((
        Seen {
            id,
            hash: zumen_drawing::Hash::line_type(lt),
        },
        lt.clone(),
    ))
}

pub(super) fn measure(
    extension: &str,
    bytes: &[u8],
    threads: usize,
    runs: usize,
    decoded: u64,
) -> Result<(), String> {
    if !matches!(extension, "dxf" | "dwg") {
        return Err("pure-diff 測定は dxf / dwg に対応".to_owned());
    }
    let opened = probe(decoded, |cx| {
        AcadLive::open_with_threads(bytes, threads, cx)
    });
    println!("open_ms\t{:.3}", opened.micros / 1000.0);
    let mut live = required(opened, "live.open")?;
    println!("rows\t{}", live.live_count());
    let model = required(probe(decoded, |cx| live.drawing(cx)), "live.drawing")?;

    let is_implicit = model.text_styles.is_empty()
        && model.dimension_styles.is_empty()
        && model.layers.iter().any(|l| l.name == "MOD_A");

    if is_implicit {
        let mut el = model.spaces[0]
            .elements
            .first()
            .ok_or("モデル要素がない")?
            .clone();
        let blk_layer = model
            .layers
            .iter()
            .find(|l| l.name == "BLK_ONLY")
            .ok_or("BLK_ONLY 画層がない")?;
        el.layer = blk_layer.id;
        if let Some(blk_lt) = model.line_types.iter().find(|l| l.name == "BLK_LT") {
            el.style.line_type = Inherit::Own(blk_lt.id);
        }
        bench_op(
            &mut live,
            "implicit.block_paper_shift",
            &Changes {
                document: None,
                edits: vec![Edit::Add {
                    place: "space/0".to_owned(),
                    element: Box::new(Placed::Model(el)),
                }],
            },
            runs,
            decoded,
        )?;
        return Ok(());
    }

    // 0. 基準: モデル空間の線分移動
    if let Some((seen, _)) = find_model_seen_by_handle(&model, 0x1000) {
        bench_op(
            &mut live,
            "model.transform",
            &Changes {
                document: None,
                edits: vec![Edit::Transform {
                    target: seen,
                    transform: Affine::translation(1.25, -0.75),
                }],
            },
            runs,
            decoded,
        )?;
    }

    // 1. 表 4 種の追加・置き換え・削除
    if let Some(base_layer) = model.layers.first() {
        let mut l = base_layer.clone();
        l.name = "BENCH_LAYER".to_owned();
        bench_op(
            &mut live,
            "table.layer_add",
            &Changes {
                document: None,
                edits: vec![Edit::AddLayer { layer: Box::new(l) }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some((seen, mut wall)) = find_layer_seen(&model, "WALL") {
        wall.name = "WALL_REN".to_owned();
        bench_op(
            &mut live,
            "table.layer_replace",
            &Changes {
                document: None,
                edits: vec![Edit::ReplaceLayer {
                    target: seen.clone(),
                    layer: Box::new(wall),
                }],
            },
            runs,
            decoded,
        )?;
        bench_op(
            &mut live,
            "table.layer_remove",
            &Changes {
                document: None,
                edits: vec![Edit::RemoveLayer { target: seen }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some((seen, _)) = find_ltype_seen(&model, "DASHED") {
        bench_op(
            &mut live,
            "table.ltype_remove",
            &Changes {
                document: None,
                edits: vec![Edit::RemoveLineType { target: seen }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some(base_lt) = model.line_types.first() {
        let mut lt = base_lt.clone();
        lt.name = "BENCH_LT".to_owned();
        bench_op(
            &mut live,
            "table.ltype_add",
            &Changes {
                document: None,
                edits: vec![Edit::AddLineType {
                    line_type: Box::new(lt),
                }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some(base_ts) = model.text_styles.first() {
        let mut ts = base_ts.clone();
        ts.name = "BENCH_TS".to_owned();
        bench_op(
            &mut live,
            "table.style_add",
            &Changes {
                document: None,
                edits: vec![Edit::AddTextStyle {
                    style: Box::new(ts),
                }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some(base_ds) = model.dimension_styles.first() {
        let mut ds = base_ds.clone();
        ds.name = "BENCH_DS".to_owned();
        bench_op(
            &mut live,
            "table.dimstyle_add",
            &Changes {
                document: None,
                edits: vec![Edit::AddDimensionStyle {
                    style: Box::new(ds),
                }],
            },
            runs,
            decoded,
        )?;
    }

    // 2. ペーパー空間の追加・削除
    if let Some((sheet_place, sheet_id)) = find_first_sheet_place(&model) {
        let p_el = Element {
            shape: Shape::Line {
                start: PaperPoint {
                    sheet: sheet_id,
                    x: 12.0,
                    y: 14.0,
                },
                end: PaperPoint {
                    sheet: sheet_id,
                    x: 42.0,
                    y: 34.0,
                },
            },
            layer: model.layers[0].id,
            style: default_style(),
            source: Ref::default(),
        };
        bench_op(
            &mut live,
            "paper.add",
            &Changes {
                document: None,
                edits: vec![Edit::Add {
                    place: sheet_place.clone(),
                    element: Box::new(Placed::Paper(p_el)),
                }],
            },
            runs,
            decoded,
        )?;
        if let Some(first_p) = model.sheets[0].elements.first()
            && let Some(Key::Handle(ph)) = first_p.source.key()
        {
            let seen = Seen {
                id: format!("{sheet_place}/h{ph:X}"),
                hash: zumen_drawing::Hash::element(first_p),
            };
            bench_op(
                &mut live,
                "paper.remove",
                &Changes {
                    document: None,
                    edits: vec![Edit::Remove { target: seen }],
                },
                runs,
                decoded,
            )?;
        }
    }

    // 3. 属性つき INSERT と拡張情報（XDATA/厚さ）
    if let Some((seen, mut ins)) = find_model_seen_by_handle(&model, 0x106) {
        bench_op(
            &mut live,
            "attrib_insert.transform",
            &Changes {
                document: None,
                edits: vec![Edit::Transform {
                    target: seen.clone(),
                    transform: Affine::translation(2.0, -1.0),
                }],
            },
            runs,
            decoded,
        )?;
        if let Shape::Symbol(sym) = &mut ins.shape
            && let Some(attr) = sym.attributes.first_mut()
        {
            attr.text.content = "BENCH-ATTR".to_owned();
        }
        bench_op(
            &mut live,
            "attrib_insert.replace",
            &Changes {
                document: None,
                edits: vec![Edit::Replace {
                    target: seen,
                    element: Box::new(Placed::Model(ins)),
                }],
            },
            runs,
            decoded,
        )?;
    }
    if let Some((seen, _)) = find_model_seen_by_handle(&model, 0x140) {
        bench_op(
            &mut live,
            "extension_xdata.transform",
            &Changes {
                document: None,
                edits: vec![Edit::Transform {
                    target: seen,
                    transform: Affine::translation(3.0, 2.0),
                }],
            },
            runs,
            decoded,
        )?;
    }

    // 4. DIMENSION の追加・置き換え（*D 再構築）
    if let Some(ds) = model.dimension_styles.first() {
        let dim_el = make_linear_dim(model.layers[0].id, &ds.name, 0.0, 0.0);
        bench_op(
            &mut live,
            "dimension.add",
            &Changes {
                document: None,
                edits: vec![Edit::Add {
                    place: "space/0".to_owned(),
                    element: Box::new(Placed::Model(dim_el.clone())),
                }],
            },
            runs,
            decoded,
        )?;
        // 1 件だけ足した状態にして、Replace（*D 再構築）を測り、最後に undo で戻す
        let mut rereads = false;
        let added = required(
            probe(decoded, |cx| {
                let (res, r) = live.apply_rereading(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Add {
                            place: "space/0".to_owned(),
                            element: Box::new(Placed::Model(dim_el)),
                        }],
                    },
                    cx,
                );
                rereads = r;
                res
            }),
            "dim.setup",
        )?;
        if rereads {
            return Err("dimension.setup: rereads=true".to_owned());
        }
        let ap = added.first().ok_or("dim.setup")?;
        let dim_id = ap.id.clone().ok_or("id")?;
        let dim_hash = ap.hash.ok_or("hash")?;
        let m_after = required(probe(decoded, |cx| live.drawing(cx)), "dim.drawing")?;
        let mut dim_repl = m_after.spaces[0].elements.last().ok_or("dim.last")?.clone();
        dim_repl.shape = transform::transform(&dim_repl.shape, &Affine::translation(4.0, 1.0))
            .ok_or_else(|| "transform: none".to_owned())?;
        bench_op(
            &mut live,
            "dimension.replace",
            &Changes {
                document: None,
                edits: vec![Edit::Replace {
                    target: Seen {
                        id: dim_id,
                        hash: dim_hash,
                    },
                    element: Box::new(Placed::Model(dim_repl)),
                }],
            },
            runs,
            decoded,
        )?;
        required(probe(decoded, |cx| live.undo(cx)), "dim.cleanup")?;
    }

    // 5. ACAD_TABLE の追加・置き換え（*T 再構築）・削除（DXF）
    if extension == "dxf" {
        let tbl_el = make_table(model.layers[0].id, 20.0, 10.0, "T1", "T2");
        bench_op(
            &mut live,
            "acad_table.add",
            &Changes {
                document: None,
                edits: vec![Edit::Add {
                    place: "space/0".to_owned(),
                    element: Box::new(Placed::Model(tbl_el.clone())),
                }],
            },
            runs,
            decoded,
        )?;
        let mut rereads = false;
        let added = required(
            probe(decoded, |cx| {
                let (res, r) = live.apply_rereading(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Add {
                            place: "space/0".to_owned(),
                            element: Box::new(Placed::Model(tbl_el)),
                        }],
                    },
                    cx,
                );
                rereads = r;
                res
            }),
            "table.setup",
        )?;
        if rereads {
            return Err("acad_table.setup: rereads=true".to_owned());
        }
        let ap = added.first().ok_or("table.setup")?;
        let tbl_seen = Seen {
            id: ap.id.clone().ok_or("id")?,
            hash: ap.hash.ok_or("hash")?,
        };
        let m_after = required(probe(decoded, |cx| live.drawing(cx)), "tbl.drawing")?;
        let mut tbl_repl = m_after.spaces[0].elements.last().ok_or("tbl.last")?.clone();
        if let Shape::Table(t) = &mut tbl_repl.shape {
            t.cells[0].content = CellContent::Text {
                content: "BENCH-T".to_owned(),
                spans: Vec::new(),
            };
        }
        bench_op(
            &mut live,
            "acad_table.replace",
            &Changes {
                document: None,
                edits: vec![Edit::Replace {
                    target: tbl_seen.clone(),
                    element: Box::new(Placed::Model(tbl_repl)),
                }],
            },
            runs,
            decoded,
        )?;
        bench_op(
            &mut live,
            "acad_table.remove",
            &Changes {
                document: None,
                edits: vec![Edit::Remove { target: tbl_seen }],
            },
            runs,
            decoded,
        )?;
        required(probe(decoded, |cx| live.undo(cx)), "table.cleanup")?;
    }

    Ok(())
}
