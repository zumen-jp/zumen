//! 原本の符号化を変えず、編集対象だけが変わることを照合する。

use zumen_base::{Budget, CancelToken, Cx, Diagnostics};
use zumen_landxml::{CoordinateEdit, LandXml, edit_coordinates};
use zumen_sdk::Codec;

const XML: &str = r#"<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
<Project name="設計"><Feature><Property label="applicationCriterion" value="MlitLandXmlVer.1.8"/></Feature></Project>
<Surfaces><Surface><Definition surfType="TIN"><Pnts><P id='17'>1 2 3</P></Pnts><Faces><F>8 17 2</F></Faces></Definition></Surface></Surfaces>
<Alignments><Alignment><Profile><ProfAlign><PVI>12 13<!--注記--></PVI></ProfAlign></Profile><CrossSects><CrossSect><DesignCrossSectSurf><CrossSectPnt code='CL'>-8 2</CrossSectPnt></DesignCrossSectSurf></CrossSect></CrossSects></Alignment></Alignments>
<Feature xmlns="urn:other"><PVI>1 2</PVI></Feature></LandXML>"#;

#[test]
fn edits_three_kinds_in_original_encoding_and_preserves_all_other_bytes() {
    let expected = XML
        .replace("1 2 3</P>", "1 2.25 -3.125</P>")
        .replace("12 13<!--", "10.1234 14<!--")
        .replace("-8 2</CrossSectPnt>", "-7.5 0</CrossSectPnt>");
    for encoding in ["UTF-8", "Shift_JIS", "UTF-16LE", "UTF-16BE"] {
        let encode = |s: &str| -> Vec<u8> {
            let label = if encoding.starts_with("UTF-16") {
                "UTF-16"
            } else {
                encoding
            };
            let s = format!("<?xml version='1.0' encoding='{label}'?>\r\n{s}");
            match encoding {
                "UTF-16LE" => [0xff, 0xfe]
                    .into_iter()
                    .chain(s.encode_utf16().flat_map(u16::to_le_bytes))
                    .collect(),
                "UTF-16BE" => [0xfe, 0xff]
                    .into_iter()
                    .chain(s.encode_utf16().flat_map(u16::to_be_bytes))
                    .collect(),
                "Shift_JIS" => encoding_rs::SHIFT_JIS.encode(&s).0.into_owned(),
                _ => s.into_bytes(),
            }
        };
        let source = encode(XML);
        let start = |needle: &str| encode(XML.split_once(needle).unwrap().0).len() as u64;
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let file = LandXml::read(&source, &mut cx).unwrap();
        let edits = [
            CoordinateEdit {
                start: start("<P id="),
                coordinates: &[1., 2.25, -3.125],
            },
            CoordinateEdit {
                start: start("<PVI>12"),
                coordinates: &[10.1234, 14.],
            },
            CoordinateEdit {
                start: start("<CrossSectPnt "),
                coordinates: &[-7.5, 0.],
            },
        ];
        assert_eq!(
            edit_coordinates(&file, &edits, &mut cx).unwrap(),
            encode(&expected),
            "{encoding}"
        );
        for invalid in [
            CoordinateEdit {
                start: start("<PVI>1 2"),
                coordinates: &[1., 2.],
            },
            CoordinateEdit {
                start: start("<PVI>12"),
                coordinates: &[10.12345, 14.],
            },
            CoordinateEdit {
                start: start("<P id="),
                coordinates: &[1., 2.],
            },
        ] {
            assert!(edit_coordinates(&file, &[invalid], &mut cx).is_err());
        }
        assert_eq!(edit_coordinates(&file, &[], &mut cx).unwrap(), source);
    }
}
