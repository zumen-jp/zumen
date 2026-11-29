//! 合成の XYZ を読み、点群の領域モデルに移す（#373）。

use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Limits, codes};
use zumen_pointcloud::PointCloud;
use zumen_sdk::{Codec, Error, Lift};
use zumen_xyz::Xyz;

fn open(bytes: &[u8]) -> Result<(PointCloud, Vec<Code>), Error> {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Xyz::read(bytes, &mut cx)?;
    let cloud = file.lift(&mut cx)?;
    Ok((cloud, diag.iter().map(|d| d.code()).collect()))
}

#[test]
fn reads_intensity_and_color_columns() {
    let text = "// x y z i r g b\nX,Y,Z,I,R,G,B\n1,2,3,100,255,0,0\n4;5;6;200;0;255;0\n7 8 9 300 0 0 255\n1 2\n";
    let (cloud, codes) = open(text.as_bytes()).unwrap();
    assert_eq!(cloud.points.easting, [1.0, 4.0, 7.0]);
    assert_eq!(cloud.points.northing, [2.0, 5.0, 8.0]);
    assert_eq!(cloud.points.intensity.as_ref().unwrap(), &[100, 200, 300]);
    assert_eq!(cloud.points.color.as_ref().unwrap()[1], [0, 65535, 0]);
    // 見出しの行と短い行を読まない
    assert_eq!(codes, [codes::XYZ_LINE_INVALID, codes::XYZ_CRS_MISSING]);
}

#[test]
fn writes_selected_columns_with_explicit_precision_and_default_dpf_layout() {
    use zumen_xyz::export::{Columns, Options, write};
    let (cloud, _) = open(b"1.125 -2.375 3 400 255 0 1\n").unwrap();
    let mut budget = Budget::default();
    let mut diagnostics = Diagnostics::new();
    let token = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &token);
    let (bytes, changes) = write(&cloud, &Options::default(), &mut cx).unwrap();
    assert_eq!(bytes, b"1.125,-2.375,3,400,255,0,1\n");
    assert!(changes.dropped.is_empty());
    for (cols, header, values) in [
        (Columns::Xyz, "# X;Y;Z", "1.12;-2.38;3.00"),
        (Columns::Xyzi, "# X;Y;Z;I", "1.12;-2.38;3.00;400"),
        (Columns::Xyzrgb, "# X;Y;Z;R;G;B", "1.12;-2.38;3.00;255;0;1"),
        (
            Columns::Xyzirgb,
            "# X;Y;Z;I;R;G;B",
            "1.12;-2.38;3.00;400;255;0;1",
        ),
    ] {
        let options = Options {
            delimiter: ';',
            columns: Some(cols),
            precision: Some(2),
            header: true,
        };
        let (bytes, changes) = write(&cloud, &options, &mut cx).unwrap();
        assert_eq!(bytes, format!("{header}\n{values}\n").as_bytes());
        assert_eq!(changes.rounded, 1);
        assert!((changes.maximum - 0.005).abs() < 1e-12);
    }
}

#[test]
fn records_ambiguous_dark_sixteen_bit_colors_as_rounded() {
    let (mut cloud, _) = open(b"0 1 2 25 10 20 30\n").unwrap();
    cloud.points.color = Some(vec![[1, 128, 255]]);
    let mut budget = Budget::default();
    let mut diagnostics = Diagnostics::new();
    let token = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &token);
    let (bytes, changes) = zumen_xyz::export::write(&cloud, &Default::default(), &mut cx).unwrap();
    assert_eq!(bytes, b"0,1,2,25,0,0,1\n");
    assert_eq!(changes.rounded_colors, 1);
    assert_eq!(open(&bytes).unwrap().0.points.color.unwrap(), [[0, 0, 257]]);
}

#[test]
fn reads_plain_coordinates_and_tells_unknown_columns() {
    let (cloud, codes) = open(b"1 2 3\r\n4 5 6\r\n").unwrap();
    assert_eq!(cloud.points.height, [3.0, 6.0]);
    assert_eq!(cloud.points.attributes(), ["position"]);
    assert_eq!(codes, [codes::XYZ_CRS_MISSING]);
    let (_, codes) = open(b"1 2 3 4 5\n").unwrap();
    assert_eq!(codes, [codes::XYZ_COLUMN_DROPPED, codes::XYZ_CRS_MISSING]);
    assert!(matches!(open(b"no numbers\n"), Err(Error::Invalid)));
}

#[test]
fn excess_cells_retain_the_source_line_for_conversion() {
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancel);
    let file = Xyz::read(b"# abc\n1 2 3 4 5\n10 20 30 40 50\n", &mut cx).unwrap();
    let cloud = file.lift(&mut cx).unwrap();
    assert_eq!(cloud.omissions.len(), 2);
    for (loss, &(start, end)) in cloud.omissions.iter().zip(&file.spans) {
        assert_eq!(loss.attribute, "extra-columns");
        assert_eq!(loss.values, 2);
        assert_eq!(
            loss.source.bytes().map(|r| (r.start, r.end)),
            Some((start, end))
        );
    }
}
