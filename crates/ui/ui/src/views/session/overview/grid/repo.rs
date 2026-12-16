//! A repo's rows: `▾ project  remote`, then `feat/x   ↑3 •12 +4   !156  ● comments  ● ci   ✎ 2`.

use groove_types::{Repo, Worktree, WorktreeDelivery};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::{INSET, Out, TREE};
use crate::components::delivery::{ci_said, ended, of_state, review_said};
use crate::hit::Target;
use crate::views::grid::rule::cut_end;
use crate::views::grid::{Row, Span};

pub(super) fn rows<'a>(out: &mut Out<'a, '_>, repo: &'a Repo, held: &[&'a Worktree], open: bool) {
    let key = repo.id.as_str();
    let fold = Target::CardFold(key.to_string());
    let mut head = Row::blank();
    head.to(INSET);
    head.push(Span::folded(open, Role::Faint).on(fold.clone()));
    head.push(Span::gap(1).on(fold.clone()));
    head.push(Span::named(repo.project.as_str(), Role::Text).on(fold));
    head.push(Span::gap(2));
    head.push(Span::thin(key, Role::Faint));
    out.folding(head, key);
    if open && held.is_empty() {
        let mut row = Row::blank();
        row.to(INSET).push(Span::thin("No worktree.", Role::Faint));
        out.folding(row, key);
    }
    if open {
        for one in held {
            let row = worktree(out, one);
            out.folding(row, key);
        }
    }
    out.push(Row::blank());
}

/// The branch, what git counts, then its MR; a click picks the worktree, `enter` opens it.
fn worktree<'a>(out: &Out<'a, '_>, one: &'a Worktree) -> Row<'a> {
    let seen = out.seen;
    let delivery = seen.app.delivery.row(&one.id, seen.open.status_of(&one.id));
    let told = said(&delivery);
    let wide: usize = told.iter().map(Span::width).sum();
    let room = seen.cols.saturating_sub(TREE + wide + 1);
    let mut row = Row::blank();
    row.to(TREE)
        .push(Span::thin(cut_end(&one.branch, room), Role::Muted));
    row.spans.extend(told);
    row.target = Some(Target::Worktree(one.id.clone()));
    row.enter = Some(Target::WorktreeOpened(one.id.clone()));
    row
}

/// What follows the branch: the counts git gives, then the MR, its review, its run, its notes.
fn said<'a>(delivery: &WorktreeDelivery) -> Vec<Span<'a>> {
    let status = delivery.status;
    let mut out = Vec::new();
    let counts = [
        ("↑", status.ahead, Role::Working),
        ("↓", status.behind, Role::Ghost),
        ("+", status.staged, Role::Ok),
        ("•", status.modified, Role::Warn),
    ];
    let shown = counts.iter().filter(|(_, count, _)| *count > 0);
    for (at, (mark, count, role)) in shown.enumerate() {
        out.push(Span::gap(if at == 0 { 3 } else { 1 }));
        out.push(Span::thin(format!("{mark}{count}"), *role));
    }
    let Some(mr) = delivery.mr.as_ref() else {
        return out;
    };
    let role = if delivery.stale {
        Role::Ghost
    } else {
        of_state(mr.state)
    };
    out.push(Span::gap(3));
    out.push(Span::thin(mr.named(), role).on(Target::MrPage(mr.url.clone())));
    let words = match ended(mr.state) {
        Some(one) => vec![one],
        None => {
            let review = mr.review.map(review_said);
            review.into_iter().chain(delivery.ci.map(ci_said)).collect()
        }
    };
    for (word, role) in words {
        out.extend([Span::gap(2), Span::icon(Mark::State, role), Span::gap(1)]);
        out.push(Span::thin(word, role));
    }
    if delivery.notes > 0 {
        let note = Span::icon(Mark::Note, Role::Faint);
        out.extend([Span::gap(3), note, Span::gap(1)]);
        out.push(Span::thin(delivery.notes.to_string(), Role::Faint));
    }
    out
}
