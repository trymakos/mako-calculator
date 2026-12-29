use calc_core::{
    HistoryBucket, HistoryEntry, bucket_for, format_expression_localized, format_localized,
};
use mako_core::Edges;
use mako_theme::ButtonRole;
use mako_ui::{Element, FontWeight, Label, LayoutStyle, TextAlign, ViewContext};

use crate::app::CalcMessage;
use crate::i18n::{localize_prog_expression, strings};

/// Builds Mako's exact History sidebar content: relative date section headers (`Hoje`,
/// `Últimos 7 dias`, ...), crisp hairline dividers between groups, and borderless 2-line
/// left-aligned rows with `…` ellipsis and smooth hover/selection highlight pills.
pub(crate) fn build_history_sidebar(
    entries: &[HistoryEntry],
    selected: Option<usize>,
    ctx: &ViewContext<'_>,
) -> Element<CalcMessage> {
    let s = strings(ctx.locale);
    if entries.is_empty() {
        return Element::vstack(vec![
            Label::new(s.history_empty)
                .id("history-empty")
                .font_size(12.5)
                .align(TextAlign::Center)
                .secondary()
                .style(LayoutStyle::default().padding(Edges::new(36.0, 8.0, 8.0, 8.0)))
                .into_element(),
        ])
        .id("history-sidebar")
        .into_element();
    }

    let now = ctx.now_unix_s;
    let mut rows = Vec::with_capacity(entries.len() + 6);
    let mut prev_bucket: Option<HistoryBucket> = None;

    for (idx, item) in entries.iter().enumerate() {
        let bucket = bucket_for(item.timestamp_unix_s, now);
        if prev_bucket != Some(bucket) {
            if prev_bucket.is_some() {
                rows.push(Element::divider());
            }
            let heading = match bucket {
                HistoryBucket::Today => s.history_today,
                HistoryBucket::Yesterday => s.history_yesterday,
                HistoryBucket::Last7Days => s.history_last_7_days,
                HistoryBucket::Last30Days => s.history_last_30_days,
                HistoryBucket::Older => s.history_older,
            };
            rows.push(
                Label::new(heading)
                    .id(format!("history-bucket-{idx}"))
                    .font_size(12.0)
                    .weight(FontWeight::Semibold)
                    .secondary()
                    .style(
                        LayoutStyle::default()
                            .height(22.0)
                            .padding(Edges::new(2.0, 8.0, 2.0, 10.0)),
                    )
                    .into_element(),
            );
            prev_bucket = Some(bucket);
        }

        let expr = localize_prog_expression(
            &format_expression_localized(&item.expression, s.decimal_sep, s.thousands_sep),
            s,
        );
        let result = format_localized(&item.result, s.decimal_sep, s.thousands_sep);
        rows.push(
            Element::button(
                format!("history-item-{idx}"),
                result,
                CalcMessage::RecallHistory(idx),
            )
            .sublabel(expr)
            .role(ButtonRole::ListRow)
            .font_size(15.0)
            .selected(selected == Some(idx))
            .style(LayoutStyle::default().height(48.0))
            .into_element(),
        );
    }

    Element::vstack(rows)
        .id("history-sidebar")
        .style(LayoutStyle::default().gap(2.0))
        .into_element()
}
