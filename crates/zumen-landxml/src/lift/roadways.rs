//! J-LandXML Ver.1.8 4-3-44〜47 の `Roadways` / `Roadway` / `Speeds` / `DesignSpeed` を移す。
use super::*;

pub(super) struct PendingRoadway<'d> {
    element: &'d Element,
    alignment_refs_raw: Option<String>,
    roadway: Roadway,
}

impl<'d> Reader<'d, '_, '_> {
    fn enter(&mut self, element: &Element) -> Result<(), Error> {
        self.cx.enter().map_err(|stop| {
            let at = self.at(element);
            self.cx.report(stop.to_diagnostic().at(at));
            Error::Stopped(stop)
        })
    }

    /// 4-3-44 `Roadways`。子の `Roadway` を入力順で集め、未対応の子は出所付きで診断する。
    pub(super) fn roadways(
        &mut self,
        element: &'d Element,
        out: &mut Vec<PendingRoadway<'d>>,
    ) -> Result<(), Error> {
        self.reserve_values(element)?;
        self.enter(element)?;
        let result = (|| {
            for child in self.children(element) {
                self.charge(child, Kind::Work, 1)?;
                match self.local(child) {
                    b"Roadway" => out.push(self.roadway(child)?),
                    _ => self.unsupported(child),
                }
            }
            Ok(())
        })();
        self.cx.leave();
        result
    }

    /// 4-3-45 `Roadway`。属性と子の `Speeds` を読み、線形参照は全 `Alignment` の読み取り後に解く。
    fn roadway(&mut self, element: &'d Element) -> Result<PendingRoadway<'d>, Error> {
        self.spend(element, 1)?;
        self.enter(element)?;
        let result = (|| {
            let name = self.copy_attribute(element, b"name")?;
            let description = self.copy_attribute(element, b"desc")?;
            let alignment_refs_raw = self.copy_attribute(element, b"alignmentRefs")?;
            let mut start_station = self.optional_station(element, b"staStart", "staStart").0;
            let mut end_station = self.optional_station(element, b"staEnd", "staEnd").0;
            if let (Some(start), Some(end)) = (start_station, end_station)
                && end < start
            {
                self.invalid(element, "range");
                start_station = None;
                end_station = None;
            }
            let mut design_speeds = Vec::new();
            for child in self.children(element) {
                self.charge(child, Kind::Work, 1)?;
                match self.local(child) {
                    b"Speeds" => self.speeds(child, &mut design_speeds)?,
                    _ => self.unsupported(child),
                }
            }
            Ok(PendingRoadway {
                element,
                alignment_refs_raw,
                roadway: Roadway {
                    name,
                    description,
                    alignment_refs: Vec::new(),
                    start_station,
                    end_station,
                    design_speeds,
                    source: self.at(element),
                },
            })
        })();
        self.cx.leave();
        result
    }

    /// 4-3-46 `Speeds`。子の `DesignSpeed` を入力順で集める。
    fn speeds(&mut self, element: &Element, out: &mut Vec<DesignSpeed>) -> Result<(), Error> {
        self.enter(element)?;
        let result = (|| {
            for child in self.children(element) {
                self.charge(child, Kind::Work, 1)?;
                match self.local(child) {
                    b"DesignSpeed" => {
                        if let Some(speed) = self.design_speed(child)? {
                            out.push(speed);
                        }
                    }
                    _ => self.unsupported(child),
                }
            }
            Ok(())
        })();
        self.cx.leave();
        result
    }

    /// 4-3-47 `DesignSpeed`。正の有限速度と任意の測点区間を読み、不正なら区間全体を除く。
    fn design_speed(&mut self, element: &Element) -> Result<Option<DesignSpeed>, Error> {
        self.spend(element, 1)?;
        self.enter(element)?;
        let result = (|| {
            for child in self.children(element) {
                self.charge(child, Kind::Work, 1)?;
                self.unsupported(child);
            }
            let speed = self.number(element, b"speed").and_then(positive);
            if speed.is_none() {
                self.invalid(element, "speed");
            }
            let (start_station, start_ok) = self.optional_station(element, b"staStart", "staStart");
            let (end_station, end_ok) = self.optional_station(element, b"staEnd", "staEnd");
            let mut range_ok = true;
            if let (Some(start), Some(end)) = (start_station, end_station)
                && end < start
            {
                self.invalid(element, "range");
                range_ok = false;
            }
            let Some(speed) = speed.filter(|_| start_ok && end_ok && range_ok) else {
                return Ok(None);
            };
            let description = self.copy_attribute(element, b"desc")?;
            Ok(Some(DesignSpeed {
                start_station,
                end_station,
                speed,
                description,
                source: self.at(element),
            }))
        })();
        self.cx.leave();
        result
    }

    fn optional_station(
        &mut self,
        element: &Element,
        attr: &[u8],
        field: &'static str,
    ) -> (Option<f64>, bool) {
        if self.doc.attribute(element, None, attr).is_none() {
            return (None, true);
        }
        match self.number(element, attr) {
            Some(value) => (Some(value), true),
            None => {
                self.invalid(element, field);
                (None, false)
            }
        }
    }

    /// 全 `Alignment` の読み取り後、`Roadway.alignmentRefs` を線形 ID へ解決する。
    /// 子の出現順に依存せず、未定義・同名の曖昧参照は推測せず診断する。
    pub(super) fn resolve_roadways(
        &mut self,
        pending: Vec<PendingRoadway<'d>>,
        alignments: &[Alignment],
    ) -> Result<Vec<Roadway>, Error> {
        let Some(first) = pending.first() else {
            return Ok(Vec::new());
        };
        let align_count = u64::try_from(alignments.len()).unwrap_or(u64::MAX);
        self.charge(first.element, Kind::Work, align_count.saturating_add(1))?;
        self.charge(
            first.element,
            Kind::DecodedBytes,
            align_count.saturating_mul(64),
        )?;
        let mut by_name: BTreeMap<&str, Option<&str>> = BTreeMap::new();
        for alignment in alignments {
            let Some(name) = alignment
                .name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            by_name
                .entry(name)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(alignment.id.as_str()));
        }
        let mut roadways = Vec::with_capacity(pending.len());
        for mut item in pending {
            self.charge(item.element, Kind::Work, 1)?;
            match item.alignment_refs_raw.as_deref() {
                None => self.invalid(item.element, "alignmentRefs"),
                Some(raw) => {
                    let mut any = false;
                    for token in raw.split_whitespace() {
                        any = true;
                        self.charge(item.element, Kind::Work, 1)?;
                        match by_name.get(token) {
                            Some(Some(id)) => {
                                self.reserve_text(item.element, id.len())?;
                                item.roadway.alignment_refs.push((*id).to_string());
                            }
                            _ => self.invalid(item.element, "alignmentRefs"),
                        }
                    }
                    if !any {
                        self.invalid(item.element, "alignmentRefs");
                    }
                }
            }
            roadways.push(item.roadway);
        }
        Ok(roadways)
    }
}
