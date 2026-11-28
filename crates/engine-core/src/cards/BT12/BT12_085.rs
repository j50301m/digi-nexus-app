//! BT12-085 Beelzemon (X Antibody)（ベルゼブモンX抗体） — Digimon / Purple / Lv.6 / DP 12000 / play 13
//! digivolve: Purple Lv.5: cost 4 · [Special Digivolution Condition] [Digivolve] 1 from [Beelzemon]
//! Form: Mega · Attribute: Virus · Traits: [Demon Lord]/[Seven Great Demon Lords]/[X-Antibody]
//! [Effect] [Special Digivolution Condition] [Digivolve] 1 from [Beelzemon]
//!          [When Digivolving] If this Digimon has [Beelzemon] or [X Antibody] in its digivolution
//!          cards, trash the top card of your opponent's security stack for every 10 cards in your trash.
//!          [On Deletion] You may play 1 Digimon card with [Impmon] in its name from your trash without
//!          paying the cost.
//! [Inherited] (none)
//! [Security] (none)

use crate::card_query::catalog::bt12_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_085::PLAY_IMPMON_GATE;

/// "[Beelzemon] OR [X Antibody]" in this instance's digivolution cards (NAME match, alias-aware).
fn has_beelzemon_or_xantibody_undercard(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        query::NAME_EXACT_BEELZEMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_beelzemon_or_xantibody_undercard(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let trash = ctx.game.trash_len(ctx.controller);
    let per_ten = (trash / 10) as u8;
    if per_ten == 0 {
        return Ok(Outcome::Nothing); // fewer than 10 trash cards → trash 0
    }
    // The opponent is the other seat (2-player). `Op::TrashSecurityTop` clamps n to the live stack.
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: per_ten,
    }]))
}

/// "1 Digimon card with [Impmon] in its name" — the [On Deletion] trash-play candidate.
fn impmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_IMPMON.matches(&d)
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    // "this Digimon" — only its own deletion. (`When::OnDeletion` self-trigger already keys to self,
    // but the play-from-zone helper reads only the controller's trash, so no extra guard needed.)
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], impmon_digimon, &PLAY_IMPMON_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-085",
    name: "ベルゼブモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Beelzemon] (bare name, cost 1).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ベルゼブモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon has [Beelzemon] or [X Antibody] in its digivolution cards, trash the top card of your opponent’s security stack for every 10 cards in your trash.",
                "【進化時】このデジモンの進化元に「ベルゼブモン」か「X抗体」があるとき、自分のトラッシュ10枚ごとに、相手のセキュリティを上から1枚破棄する。",
                "【進化時】此數碼寶貝的進化元中有「墮天地獄獸」或「X抗體」時，我方廢卡區每有10張卡片，從對方安全區最上面廢除1張卡片。",
                "【进化时】当此数码宝贝的进化源中存在“别西卜兽”或“X抗体”时，我方的废弃区中每有10张卡牌，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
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
                "[On Deletion] You may play 1 Digimon card with [Impmon] in its name from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、名称に「インプモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張名稱包含「小妖獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“小妖兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEELZEMON: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_from_beelzemon() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ベルゼブモン") && r.cost == 1)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Digivolving] from [Beelzemon] (a qualifying under-card) with 20 trash cards → trash 2 sec top.
    #[test]
    fn when_digivolving_trashes_security_per_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BEELZEMON, &FILLER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BEEL"])); // [Beelzemon] Lv.6 source → qualifier under-card
        g.players[0].hand = vec!["BT12-085".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-FILL".into(); 20]; // 20 trash cards → floor(20/10) = 2
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // 3 sec cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "trashed 2 security top (20/10)"
        );
    }

    // [When Digivolving] without a qualifying under-card → no security trash.
    #[test]
    fn when_digivolving_no_qualifier_no_trash() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // NOT a qualifier
        g.players[0].hand = vec!["BT12-085".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(); 20];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "no qualifier → no security trash"
        );
    }

    // [On Deletion]: play 1 [Impmon]-name Digimon from trash for free.
    #[test]
    fn on_deletion_plays_impmon_from_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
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
        let reg = Registry::new(vec![&CARD, &IMPMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-085"])); // Beelzemon X to be deleted
        g.players[0].trash = vec!["T-IMP".into()]; // an [Impmon] in trash
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
            "[Impmon] played free from the trash"
        );
    }
}
