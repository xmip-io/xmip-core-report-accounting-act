#![forbid(unsafe_code)]
//! Bokföringslagen (1999:1078), Sweden's Accounting Act, as in force
//! through SFS 2024:342, with mervärdesskattelagen (2023:200) where it asks
//! of invoices (ADR-0072, amendment 2026-12-09).
//!
//! An invoice, an order or a receipt a Stream carries is accounting
//! information, räkenskapsinformation, of the organization that receives or
//! makes it. It is kept in the form and with the content it had when it was
//! received or made (7 kap. 1 §), through the seventh year after the end of
//! the calendar year in which the fiscal year closed, in Sweden (7 kap.
//! 2 §), or electronically in another member state, or a state outside the
//! Union 3 a § names, once Skatteverket is told where and the records can
//! be reached and printed from Sweden at once (7 kap. 3 a §); it is
//! destroyed after a transfer only where the transfer risks no change or
//! loss (7 kap. 6 §). An invoice keeps its origin, its integrity and its
//! legibility from its issue to the end of that time (17 kap. 30 §
//! mervärdesskattelagen).
//!
//! Each requirement is named in English and cited in the Swedish form.

use report::kept::Kept;
use report::{Action, Finding, Installation, Regulation, Requirement};
use report_safeguard::Duty;

/// Bokföringslagen.
#[derive(Clone, Copy, Debug)]
pub struct AccountingAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Duty {
        name: "Kept as received",
        citation: "7 kap. 1 § bokföringslagen (1999:1078)",
        says: "A Stream may change a Message on its way. An invoice or order that reaches the \
               organization through Xmip is kept in the form and with the content it had when \
               it arrived, beside what the Stream makes of it, outside Xmip or by a Stream that \
               delivers it unchanged to the organization's archive.",
        action: "Keep each accounting record Xmip carries in the form it had when it arrived, \
                 by a Stream that delivers it unchanged to the organization's archive.",
    },
    &Duty {
        name: "Kept seven years",
        citation: "7 kap. 2 § bokföringslagen (1999:1078)",
        says: "7 kap. 2 § bokföringslagen asks the accounting records kept through the seventh \
               year after the end of the calendar year in which the fiscal year closed. Xmip \
               carries them, and its audit is no accounting archive, however long [retention] \
               keeps it.",
        action: "Keep the accounting records Xmip carries for that time in the organization's \
               archive.",
    },
    &WhereKept,
    &Duty {
        name: "Transferred without change or loss",
        citation: "7 kap. 6 § bokföringslagen (1999:1078)",
        says: "Where a Stream turns an accounting record into another form and the original is \
               destroyed, the transfer is to risk no change or loss of it. Whether a Stream's \
               transformation keeps every item of the record is its design, assessed outside \
               Xmip.",
        action: "Keep the original of each accounting record a Stream transforms, or show that \
                 the transformation changes and loses nothing of it, before the original is \
                 destroyed.",
    },
    &Duty {
        name: "Invoices kept genuine, intact and legible",
        citation: "17 kap. 30 § mervärdesskattelagen (2023:200)",
        says: "Xmip encrypts what it sends between its own nodes and seals what it keeps \
               (ADR-0063). Keeping each invoice's origin, integrity and legibility from its \
               issue to the end of the time it is kept, by the organization's business \
               controls, is done outside Xmip.",
        action: "Keep each invoice's origin, integrity and legibility by business controls \
                 that link it to its delivery, from its issue to the end of the time it is \
                 kept.",
    },
];

impl Regulation for AccountingAct {
    fn name(&self) -> &'static str {
        "Bokföringslagen"
    }

    fn title(&self) -> &'static str {
        "Bokföringslagen (1999:1078), Sweden's Accounting Act, with mervärdesskattelagen \
         (2023:200)"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// Where the accounting records are kept: a node's configuration does not
/// say in which country a Storage node or a database server keeps its data
/// (open problem 450), so a gap resting on each one the node names.
struct WhereKept;

impl Requirement for WhereKept {
    fn name(&self) -> &'static str {
        "Kept in Sweden, or where 3 a § allows"
    }

    fn citation(&self) -> &'static str {
        "7 kap. 2 och 3 a §§ bokföringslagen (1999:1078)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let kept = Kept::of(installation);
        let mut behind = kept.servers;
        if !kept.listed.is_empty() {
            behind.push(kept.nodes);
        }
        Finding::gap(
            "A node's configuration does not say in which country each Storage node and \
             database server keeps what it keeps, and Xmip never reads it from an address or a \
             name.",
            behind,
            vec![
                Action::outside(
                    "Record, for each Storage node and database server that keeps accounting \
                     records, the country it keeps them in.",
                ),
                Action::outside(
                    "Keep each Storage node and database server that keeps accounting records \
                     in Sweden, or tell Skatteverket where they are kept, as 7 kap. 3 a § asks.",
                ),
            ],
        )
    }
}

#[cfg(test)]
mod tests;
