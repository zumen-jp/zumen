//! 開いたときの変換の診断を、どの図形の分かが分かる形で持つ。
//!
//! 診断の収集先は、code と台帳のまとめる値が同じ診断を、届いた順に 1 つへまとめる。まとめた後では、
//! どの図形の分かが分からない。ここでは図形ごとに分けて持ち、読むときにまとめ直す。まとめ直した結果は、
//! 1 つの収集先へ順に報告したときと同じになる（件数は足し、値は最初のもの、場所は届いた順）。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Diagnostic, Diagnostics, Key, Ref};
use zumen_live::RowId;

/// 図形の分の鍵。（その図形より前にできたモデル空間の行の数、その間での順）。行になった図形は、その行の
/// 添字と [`ROW`]。ブロック定義とほかのレイアウトの中身は、行の数を [`AFTER`] とする。図形の順に並ぶ
type EntityKey = (usize, usize);

/// 行になった図形の分の、鍵の 2 つ目
const ROW: usize = usize::MAX;

/// ブロック定義とほかのレイアウトの中身の分の、鍵の 1 つ目
const AFTER: usize = usize::MAX;

/// 分けて持つ図形のハンドルと出所
pub type Owner = (u64, Ref);

/// 表のレコードの分の鍵。（開いたときに読む表の順、殻 DB での位置）。表は線種・画層・寸法スタイル・
/// 文字スタイルの順に、その中は殻 DB の順に読むので、鍵の順が届いた順になる
pub type RecordKey = (u8, usize);

/// 診断を差し替える図形。モデル空間の行か、ハンドルで分けて持つ用紙・ブロック定義の図形か、表のレコード
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoteOwner {
    Row(RowId),
    Element(u64),
    Record(RecordKey),
}

/// 開いたときの変換の診断。場所は開いたファイルの位置
#[derive(Clone, Debug, Default)]
pub struct LiftNotes {
    /// 表より前の分（DWG のオブジェクトの復号・ヘッダー）
    pub head: Vec<Diagnostic>,
    /// 表のレコードの分。診断の出たレコードだけを持つ
    records: BTreeMap<RecordKey, Vec<Diagnostic>>,
    /// 表より後で、図形より前の分
    pub before_entities: Vec<Diagnostic>,
    /// 図形の分。診断の出た所だけを持つ
    entities: BTreeMap<EntityKey, Vec<Diagnostic>>,
    /// 図形より後の分（レイアウトの並びなど）
    pub tail: Vec<Diagnostic>,
    /// 行にならなかった図形のうち、ハンドルで分けて持つ分の鍵と、その図形の出所
    owned: BTreeMap<u64, (EntityKey, Ref)>,
    /// 2 つ以上の図形が持つハンドル。分けて持たない
    clashed: BTreeSet<u64>,
    /// 最後に足した、分けて持たない図形の分の鍵
    last_gap: Option<EntityKey>,
    /// 次に使う、鍵の 2 つ目
    next_part: usize,
}

impl LiftNotes {
    /// 収集先に溜まった診断を、直前の図形の分として取り分ける。`noting` はその図形より前にできた行の数と、
    /// 行にならなかったときに分けて持つ図形、`rows_now` は今の行の数
    pub fn take_entity(
        &mut self,
        noting: Option<(usize, Option<Owner>)>,
        rows_now: usize,
        diag: &mut Diagnostics,
    ) {
        let Some((rows_before, owner)) = noting else {
            return;
        };
        if diag.is_empty() {
            return;
        }
        let taken = core::mem::replace(diag, Diagnostics::with_max_places(usize::MAX)).into_vec();
        if rows_now > rows_before {
            self.entities.insert((rows_before, ROW), taken);
            return;
        }
        self.push(rows_before, owner, taken);
    }

    /// ブロック定義とほかのレイアウトの中身の診断を、届いた順に足す。所有者のある分は分けて持つ
    pub fn take_after(&mut self, split: Vec<(Option<Owner>, Vec<Diagnostic>)>) {
        for (owner, taken) in split {
            if !taken.is_empty() {
                self.push(AFTER, owner, taken);
            }
        }
    }

    fn push(&mut self, group: usize, owner: Option<Owner>, taken: Vec<Diagnostic>) {
        if let Some((handle, own)) = owner {
            let key = (group, self.next_part);
            self.next_part = self.next_part.saturating_add(1);
            self.last_gap = None;
            self.entities.insert(key, taken);
            if !self.clashed.contains(&handle) && self.owned.insert(handle, (key, own)).is_some() {
                self.owned.remove(&handle);
                self.clashed.insert(handle);
            }
            return;
        }
        // 分けて持たない図形の分は、次の行か分けて持つ図形までをまとめる。未対応の図形が続く図面で、
        // 図形の数だけ診断を持たずに済む。まとめた診断を順に報告し直した結果は、1 件ずつ報告したときと変わらない
        let key = match self.last_gap {
            Some(key) if key.0 == group => key,
            _ => {
                let key = (group, self.next_part);
                self.next_part = self.next_part.saturating_add(1);
                self.last_gap = Some(key);
                key
            }
        };
        let gap = self.entities.entry(key).or_default();
        let mut merged = Diagnostics::with_max_places(usize::MAX);
        for diagnostic in core::mem::take(gap).into_iter().chain(taken) {
            merged.report(diagnostic);
        }
        *gap = merged.into_vec();
    }

    /// 収集先に溜まった診断を、表のレコード `key` の分として取り分ける
    pub fn take_record(&mut self, key: RecordKey, diag: &mut Diagnostics) {
        if diag.is_empty() {
            return;
        }
        let taken = core::mem::replace(diag, Diagnostics::with_max_places(usize::MAX)).into_vec();
        self.records.insert(key, taken);
    }

    /// 表のレコードの分を、届いた順に返す
    pub fn records(&self) -> impl Iterator<Item = (RecordKey, &[Diagnostic])> {
        self.records
            .iter()
            .map(|(key, diagnostics)| (*key, diagnostics.as_slice()))
    }

    /// 表のレコードの分
    pub fn of_record(&self, key: RecordKey) -> Option<&[Diagnostic]> {
        self.records.get(&key).map(Vec::as_slice)
    }

    /// 届いた順のすべての診断
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic> {
        self.head
            .iter()
            .chain(self.records.values().flatten())
            .chain(&self.before_entities)
            .chain(self.entities.values().flatten())
            .chain(&self.tail)
    }

    /// 図形の分を、その図形自身の出所（行と分けて持つ図形。ほかは `None`）と組にして、届いた順に返す
    pub fn entities<'a>(
        &'a self,
        row_source: impl Fn(RowId) -> Option<Ref> + 'a,
    ) -> impl Iterator<Item = (Option<Ref>, &'a [Diagnostic])> + 'a {
        let owners: BTreeMap<EntityKey, &Ref> =
            self.owned.values().map(|(key, own)| (*key, own)).collect();
        self.entities.iter().map(move |(key, diagnostics)| {
            let own = if key.1 == ROW {
                RowId::from_index(key.0).and_then(&row_source)
            } else {
                owners.get(key).map(|own| (*own).clone())
            };
            (own, diagnostics.as_slice())
        })
    }

    /// 1 つの収集先へ順に報告したときと同じ形にまとめ直す
    pub fn merged(&self) -> Vec<Diagnostic> {
        let mut merged = Diagnostics::with_max_places(usize::MAX);
        for diagnostic in self.iter() {
            merged.report(diagnostic.clone());
        }
        merged.into_vec()
    }

    /// 行になった図形の分
    pub fn of_row(&self, row: RowId) -> Option<&[Diagnostic]> {
        if row.is_virtual() {
            return None;
        }
        self.entities.get(&(row.index(), ROW)).map(Vec::as_slice)
    }

    /// 行になった図形の分を差し替え、前の分を返す。`None` と空は、診断がないことを表す
    pub fn set_row(
        &mut self,
        row: RowId,
        diagnostics: Option<Vec<Diagnostic>>,
    ) -> Option<Vec<Diagnostic>> {
        if row.is_virtual() {
            return None;
        }
        let key = (row.index(), ROW);
        match diagnostics {
            Some(diagnostics) if !diagnostics.is_empty() => self.entities.insert(key, diagnostics),
            _ => self.entities.remove(&key),
        }
    }

    /// 行か分けて持つ図形の分を差し替え、前の分を返す
    pub fn set(
        &mut self,
        owner: NoteOwner,
        diagnostics: Option<Vec<Diagnostic>>,
    ) -> Option<Vec<Diagnostic>> {
        match owner {
            NoteOwner::Row(row) => self.set_row(row, diagnostics),
            NoteOwner::Element(handle) => self.set_element(handle, diagnostics),
            NoteOwner::Record(key) => match diagnostics {
                Some(diagnostics) if !diagnostics.is_empty() => {
                    self.records.insert(key, diagnostics)
                }
                _ => self.records.remove(&key),
            },
        }
    }

    /// ハンドルで分けて持つ図形の分。出所 `own` がその図形のものでなければ `None`
    pub fn of_element(&self, handle: u64, own: &Ref) -> Option<&[Diagnostic]> {
        let (key, at) = self.owned.get(&handle)?;
        if !same_entity(at, own) {
            return None;
        }
        self.entities.get(key).map(Vec::as_slice)
    }

    /// ハンドルで分けて持つ図形のうち、診断を持つものか。寸法・表の部品を作り直す経路のように、診断を
    /// 差し替えない経路が、診断の出た図形を任せるために使う
    pub fn has_element(&self, handle: u64) -> bool {
        self.owned
            .get(&handle)
            .is_some_and(|(key, _)| self.entities.contains_key(key))
    }

    /// ハンドルで分けて持つ図形の分を差し替え、前の分を返す。分けて持たない図形は何もしない
    pub fn set_element(
        &mut self,
        handle: u64,
        diagnostics: Option<Vec<Diagnostic>>,
    ) -> Option<Vec<Diagnostic>> {
        let (key, _) = self.owned.get(&handle)?;
        match diagnostics {
            Some(diagnostics) if !diagnostics.is_empty() => self.entities.insert(*key, diagnostics),
            _ => self.entities.remove(key),
        }
    }
}

/// 診断の場所が指すレコード・ハンドル・開始バイト位置の集まり
#[derive(Clone, Debug, Default)]
pub struct NotedPlaces {
    records: BTreeSet<u64>,
    handles: BTreeSet<u64>,
    byte_starts: BTreeSet<u64>,
}

impl NotedPlaces {
    /// 場所を足す
    pub fn insert(&mut self, place: &Ref) {
        if let Some(record) = place.record() {
            self.records.insert(record);
        }
        if let Some(Key::Handle(handle)) = place.key() {
            self.handles.insert(handle);
        }
        if let Some(bytes) = place.bytes() {
            self.byte_starts.insert(bytes.start);
        }
    }

    /// 出所のレコード・ハンドル・開始バイト位置のどれかが、足した場所に含まれるか
    pub fn contains(&self, source: &Ref) -> bool {
        source
            .record()
            .is_some_and(|record| self.records.contains(&record))
            || matches!(source.key(), Some(Key::Handle(handle)) if self.handles.contains(&handle))
            || source
                .bytes()
                .is_some_and(|bytes| self.byte_starts.contains(&bytes.start))
    }

    /// ハンドルが、足した場所に含まれるか
    pub fn contains_handle(&self, handle: u64) -> bool {
        self.handles.contains(&handle)
    }

    /// 場所を 1 つも足していないか
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty() && self.handles.is_empty() && self.byte_starts.is_empty()
    }
}

/// 診断の場所が、その図形自身（出所）を指すか。レコード・バイト範囲・キーがすべて同じときだけ、自身とする
pub fn same_entity(own: &Ref, place: &Ref) -> bool {
    own.record() == place.record() && own.bytes() == place.bytes() && own.key() == place.key()
}
