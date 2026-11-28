//! BT14-038 Etemon（エテモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / digivolve Yellow 4 from Lv.4
//!   / Ultimate / Virus
//! Traits: Puppet
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Sukamon] in name: Cost 3
//!   [Security] If you have 3 or more cards with [Sukamon] in their names in your trash, you may play
//!     1 level 6 Digimon card with [Etemon] in its name from your hand without paying the cost.
//!   [On Deletion] Place this card at the bottom of your security stack.
//! [Inherited]
//!   [On Deletion] Place 1 [Etemon] from your trash at the bottom of your security stack.
//! [Security] (none extra — the [Security] above is the security-check effect)
//! Q&A: Q2413 — the `[Security]` effect plays the Lv.6 [Etemon] BEFORE the Security-Digimon battle
//!   (`[Security]` effects resolve before the §13-1-8-3 battle). Modeled by `When::Security`.
//!
//! - digivolve: printed Yellow-Lv.4 (cost 4), plus the special name-line [Sukamon] (level 4, cost 3,
//!   colour-agnostic).
//! - effect[0] `[Security]` (`When::Security`, `ActiveAt::Security`): gated on ≥3 [Sukamon]-named
//!   cards in the controller's trash → a single optional free play of a Lv.6 [Etemon]-named hand
//!   Digimon (`play_one_card_from_zones_gated`, a labeled yes/no then the pick).
//! - effect[1] printed `[On Deletion]` (self-trigger): locate the just-trashed copy of this card (trash
//!   tail) and place it at the BOTTOM of the controller's security (`Op::ToSecurityFromTrash{ top: false }`).
//! - effect[2] inherited `[On Deletion]` (`ActiveAt::Inherited`, live while buried): place 1
//!   [Etemon]-named card from the controller's trash at the BOTTOM of their security. No [Etemon] in
//!   trash ⇒ no-op.

use crate::card_query::catalog::bt14_038 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_038::INHERITED_PICK;
use crate::decision::prompt::catalog::bt14_038::SECURITY_GATE;

/// "a level 6 Digimon card with [Etemon] in its name".
fn level6_etemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && query::PRINTED_1.matches(&d)
}

fn security(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 3 or more cards with [Sukamon] in their names in your trash" — the gate.
    let sukamon_count = ctx
        .game
        .trash(p)
        .iter()
        .filter(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_CONTAINS_SUKAMON.matches(&d))
        })
        .count();
    if sukamon_count < 3 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], level6_etemon, &SECURITY_GATE)
}

fn on_deletion_self(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: false, // §4-4-2: the BOTTOM of the security stack (index 0)
        face_up: false,
    }]))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Place 1 [Etemon] from your trash at the bottom of your security stack."
    let etemon_indices: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            // §2-3-1-2: the card named exactly [Etemon] — the [Security] box above is the
            // §2-3-1-3 containment read.
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_2.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if etemon_indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = etemon_indices
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&choice) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &INHERITED_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&index) = etemon_indices.get(choice) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: false,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-038",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Sukamon] in name: Cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place this card at the bottom of your security stack.",
                "【消滅時】このカードを自分のセキュリティの下に置く。",
                "【消滅時】將這張卡片放置在我方安全區下面。",
                "【消灭时】将此卡牌置于我方的安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place 1 [Etemon] from your trash at the bottom of your security stack.",
                "【消滅時】自分のトラッシュから、「エテモン」1枚を自分のセキュリティの下に置く。",
                "【消滅時】從我方廢卡區中，將1張「悟空獸」放置在我方安全區下面。",
                "【消灭时】从我方的废弃区中，将1张“猿猴兽”置于我方的安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] If you have 3 or more cards with [Sukamon] in their names in your trash, you may play 1 level 6 Digimon card with [Etemon] in its name from your hand without paying the cost.",
                "【セキュリティ】自分のトラッシュに名称に「スカモン」を含むカードが3枚以上あるなら、自分の手札から、名称に「エテモン」を含むLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】若我方廢卡區中名稱包含「大便獸」的卡片有3張以上，從我方手牌中，1張名稱包含「悟空獸」Lv.6的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】若我方的废弃区中有3张或更多名称中包含“大便兽”的卡牌，则可以从我方的手牌中，不支付费用登场1张名称中包含“猿猴兽”的Lv.6数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_self(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV6_ETE: CardDef = CardDef {
        number: "T-ETE6",
        name: "メタルエテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn prints_special_sukamon_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name == Some("スカモン") && d.cost == 3),
            "the [Sukamon] cost-3 special line"
        );
    }

    // [Security]: with ≥3 [Sukamon] in trash, a security check reveals Etemon → play a Lv.6 [Etemon]
    // from hand free.
    #[test]
    fn security_plays_lv6_etemon_when_three_sukamon_in_trash() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &LV6_ETE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false)); // attacker
        g.players[0].security = vec!["BT14-038".into()]; // the security card that triggers [Security]
        g.players[0].trash = vec!["T-SUKA".into(), "T-SUKA".into(), "T-SUKA".into()]; // 3 [Sukamon]
        g.players[0].hand = vec!["T-ETE6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ETE6")),
            "the Lv.6 [Etemon] was played from hand for free via [Security]"
        );
    }

    // [On Deletion]: a deleted Etemon goes to the BOTTOM of its owner's security.
    #[test]
    fn on_deletion_places_self_at_security_bottom() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.players[0].battle.push(inst(1, &["BT14-038"], false)); // 7000 (will die)
        g.players[0].security = vec!["T-ATK".into()]; // an existing security card (the bottom)
        g.players[1].battle.push(inst(2, &["T-ATK"], true)); // 13000 suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("BT14-038"),
            "Etemon went to the security BOTTOM (Vec index 0)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT14-038"),
            "it left the trash"
        );
    }

    static HOST38: CardDef = CardDef {
        number: "T-HOST38",
        name: "Hostmon38",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static DEL38: CardDef = CardDef {
        number: "T-DEL38",
        name: "Deletermon38",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // inherited [On Deletion]: Etemon must be BURIED for ActiveAt::Inherited to be live. Deleting
    // the carrier places an [Etemon]-named trash card at the security bottom.
    #[test]
    fn inherited_on_deletion_places_trash_etemon_at_security_bottom() {
        let reg = Registry::new(vec![&CARD, &HOST38, &DEL38]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-038", "T-HOST38"], false));
        g.players[0].battle.push(inst(2, &["T-DEL38"], false));
        g.players[0].trash = vec!["BT14-038".into()]; // an [Etemon]-named trash card
        g.players[0].security = vec!["T-DEL38".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("BT14-038"),
            "the inherited box placed a trash [Etemon] at the security bottom"
        );
    }
}
