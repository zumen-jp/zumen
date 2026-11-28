//! 開いたときの変換の診断を、どの図形の分かが分かる形で持つ。
//!
//! 診断の収集先は、code と台帳のまとめる値が同じ診断を、届いた順に 1 つへまとめる。まとめた後では、
//! どの図形の分かが分からない。ここでは図形ごとに分けて持ち、読むときにまとめ直す。まとめ直した結果は、
//! 1 つの収集先へ順に報告したときと同じになる（件数は足し、値は最初のもの、場所は届いた順）。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Diagnostic, Diagnostics, Key, Ref};
use zumen_live::RowId;

/// 図形の分の鍵。（その図形より前にできたモデル空間の行の数、行になったか）。行になった図形は、その行の
/// 添字と `true`。行にならなかった図形は、次の行までの分を 1 つにまとめて持つ。図形の順に並ぶ
type EntityKey = (usize, bool);

/// 開いたときの変換の診断。場所は開いたファイルの位置
#[derive(Clone, Debug, Default)]
pub struct LiftNotes {
    /// 図形より前の分（DWG のオブジェクトの復号・ヘッダー・表）
    pub head: Vec<Diagnostic>,
    /// 図形の分。診断の出た所だけを持つ
    pub entities: BTreeMap<EntityKey, Vec<Diagnostic>>,
    /// 図形より後の分（ブロック定義・レイアウトなど）
    pub tail: Vec<Diagnostic>,
}

impl LiftNotes {
    /// 収集先に溜まった診断を、直前の図形の分として取り分ける。`noting` はその図形より前にできた行の数、
    /// `rows_now` は今の行の数
    pub fn take_entity(&mut self, noting: Option<usize>, rows_now: usize, diag: &mut Diagnostics) {
        let Some(rows_before) = noting else {
            return;
        };
        if diag.is_empty() {
            return;
        }
        let taken = core::mem::replace(diag, Diagnostics::with_max_places(usize::MAX)).into_vec();
        if rows_now > rows_before {
            self.entities.insert((rows_before, true), taken);
            return;
        }
        // 行にならなかった図形の分は、次の行までをまとめる。未対応の図形が続く図面で、図形の数だけ診断を
        // 持たずに済む。まとめた診断を順に報告し直した結果は、1 件ずつ報告したときと変わらない
        let gap = self.entities.entry((rows_before, false)).or_default();
        let mut merged = Diagnostics::with_max_places(usize::MAX);
        for diagnostic in core::mem::take(gap).into_iter().chain(taken) {
            merged.report(diagnostic);
        }
        *gap = merged.into_vec();
    }

    /// 届いた順のすべての診断
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic> {
        self.head
            .iter()
            .chain(self.entities.values().flatten())
            .chain(&self.tail)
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
        self.entities.get(&(row.index(), true)).map(Vec::as_slice)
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
        let key = (row.index(), true);
        match diagnostics {
            Some(diagnostics) if !diagnostics.is_empty() => self.entities.insert(key, diagnostics),
            _ => self.entities.remove(&key),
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
}

/// 診断の場所が、その図形自身（出所）を指すか。レコード・バイト範囲・キーがすべて同じときだけ、自身とする
pub fn same_entity(own: &Ref, place: &Ref) -> bool {
    own.record() == place.record() && own.bytes() == place.bytes() && own.key() == place.key()
}
