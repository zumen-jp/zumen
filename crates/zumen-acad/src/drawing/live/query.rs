//! 現在の行を矩形で選び、編集に使う正規 ID とハッシュを得る。

use zumen_base::{Cx, Kind, Stop};
use zumen_drawing::{Hash, Seen};
use zumen_live::{RowId, TableRow};
use zumen_sdk::Error;

use super::open::LiveState;

impl LiveState {
    pub(super) fn select_rect_with_cx(
        &self,
        query: [f64; 4],
        out: &mut Vec<RowId>,
        cx: &mut Cx<'_>,
    ) -> Result<(), Error> {
        let start = out.len();
        let result = (|| -> Result<(), Stop> {
            self.spatial
                .query_with_cx(self.table.bounds_column(), query, out, cx)?;
            cx.check(Kind::Work, out.len().saturating_sub(start) as u64)?;
            let mut write = start;
            for read in start..out.len() {
                if let Some(row) = out.get(read).copied()
                    && self.table.is_alive(row)
                {
                    if let Some(slot) = out.get_mut(write) {
                        *slot = row;
                    }
                    write += 1;
                }
            }
            out.truncate(write);
            Ok(())
        })();
        result.map_err(|stop| {
            out.truncate(start);
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })
    }

    pub(super) fn seen_of_row(
        &self,
        row_id: RowId,
        cx: &mut Cx<'_>,
    ) -> Result<Option<Seen>, Error> {
        cx.check(Kind::Work, 1).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        let Some(row) = self.table.row(row_id) else {
            return Ok(None);
        };
        let source = self.query_row_source(row, cx)?;
        let result = (|| -> Result<Option<Seen>, Stop> {
            let id = if let Some(handle) = row.row_handle() {
                // 接頭辞 9 バイトと大文字 16 進の桁数。文字列を確保する前に検査する。
                let digits = (64 - handle.leading_zeros()).div_ceil(4).max(1);
                cx.check(Kind::DecodedBytes, 9 + u64::from(digits))?;
                format!("space/0/h{handle:X}")
            } else {
                // キーなし・重複ハンドルの正規 ID は、現在の状態を作ったときの逆引き索引から引く。
                cx.check(Kind::Work, 1)?;
                let Some(id) = self.non_unique_ids_by_row.get(&row_id) else {
                    return Ok(None);
                };
                cx.check(Kind::DecodedBytes, id.len() as u64)?;
                if let Some(record) = source.record()
                    && record != u64::from(row.record)
                    && row.raw_handle().is_none()
                {
                    format!("space/0/r{record}")
                } else {
                    id.clone()
                }
            };
            self.shapes.check_element_copy(row, cx)?;
            let Some(element) = self.shapes.to_element(row, &self.catalog) else {
                return Ok(None);
            };
            // Ref のハッシュはキーだけを使う。保存後のレコード・バイト位置への写し替えは不要。
            let hash = Hash::element_checked(&element, cx)?;
            Ok(Some(Seen { id, hash }))
        })();
        result.map_err(|stop| {
            cx.report(stop.to_diagnostic().at(source));
            Error::Stopped(stop)
        })
    }
}

#[cfg(test)]
mod tests;
