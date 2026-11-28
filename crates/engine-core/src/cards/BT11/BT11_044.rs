//! BT11-044 MetalEtemon（メタルエテモン） — Yellow/Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Virus.
//! Digivolve: Yellow/Black Lv.5: Cost 3.
//! Effect: [On Play][When Digivolving] Reveal the top 4 cards of your deck. You may play any number of
//!           Digimon cards with [Chuumon], [Sukamon], or [Etemon] in their names whose total play costs
//!           add up to 7 or less among them without paying the costs. Trash the rest.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Black Lv.5 cost 3 line authored as TWO single-colour OR lines.
//!
//! References: Q2085.

use crate::card_query::catalog::bt11_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_044::PLAY_PICK;

/// "a Digimon card with [Chuumon], [Sukamon], or [Etemon] in its name" — the play-from-revealed
/// candidate (alias-aware contains).
fn target_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_1)
            || d.matches_name(&query::NAME_CONTAINS_SUKAMON)
            || d.matches_name(&query::NAME_CONTAINS_ETEMON))
}

fn reveal_and_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::Trash,
        play_revealed,
    ))
}

fn play_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let look = reveal.len();
    // Pick a subset (0..=N). Q2085: any number, ≤ 7 total, fewer-on-purpose / empty allowed. The pick
    // enforces only COUNT, so the play-cost SUM ≤ 7 is re-validated (over-cap → re-raise the pick).
    let chosen_offsets: Vec<DeckOffset> = loop {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Deck,
            pick_cards_from_revealed_where(
                ctx,
                &reveal,
                // Ruling 57 (1): a card with NO play cost cannot be an ADDEND of a play-cost total
                // (Q856 / the isomorphic Q2807 level sum), so it is not a candidate at all.
                |r| target_digimon(r) && r.play_cost().exists(),
                0,
                look as u8,
                &PLAY_PICK,
            ),
        )?;
        // `Option`-summed: a cost-less member invalidates the subset instead of costing 0.
        let sum: CardNumber<i32> = picked
            .iter()
            .filter_map(|&o| revealed_at(&reveal, o))
            .map(|r| r.play_cost())
            .sum();
        if sum.matches(|s| s <= 7) {
            break picked;
        }
        // sum > 7: loop → re-ask (the rejected answer was already consumed by the `?` above).
    };
    let mut ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: chosen_offsets
            .into_iter()
            .map(|offset| PlaySource::Revealed {
                batch: batch.clone(),
                offset,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-044",
    name: "メタルエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 4 cards of your deck. You may play any number of Digimon cards with [Chuumon], [Sukamon], or [Etemon] in their names whose total play costs add up to 7 or less among them without paying the costs. Trash the rest.",
            "【登場時】【進化時】自分のデッキの上から4枚オープンする。その中の名称に「チューモン」か「スカモン」か「エテモン」を含むデジモンカードを登場コスト合計7までコストを支払わずに登場できる。残りは破棄する。",
            "【登場時】【進化時】從我方卡組最上面翻開4張卡片。其中名稱包含「老鼠獸」或「大便獸」或「悟空獸」的數碼寶貝卡在登場消耗值合計7以內不需耗費消耗值即可登場。廢除其餘卡片。",
            "【登场时】【进化时】翻开我方卡组最上方的4张卡牌。可以不支付费用登场其中登场费用合计不高于7的名称中包含“吱吱兽(啾啾兽)”或“大便兽”或“猿猴兽”的数码宝贝卡牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_and_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_and_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Sukamon]-name Digimon, play cost 3.
    static SUKA3: CardDef = CardDef {
        number: "T-S3",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ABNORMAL],
        ..CardDef::EMPTY
    };
    // A [Chuumon]-name Digimon, play cost 3.
    static CHUU3: CardDef = CardDef {
        number: "T-C3",
        name: "チューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Etemon]-name Digimon, play cost 7 (>7 would block pairing).
    static ETE7: CardDef = CardDef {
        number: "T-E7",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 (SUKA3, CHUU3, ETE7, OTHER); play SUKA3 + CHUU3 (3 + 3 = 6 ≤ 7), trash rest.
    #[test]
    fn on_play_plays_two_within_cap_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &SUKA3, &CHUU3, &ETE7, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-044".into()];
        // revealed: offset0 = SUKA3, offset1 = CHUU3, offset2 = ETE7, offset3 = OTHER.
        g.players[0].deck = vec!["T-OTH".into(), "T-E7".into(), "T-C3".into(), "T-S3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // candidate list = [SUKA3, CHUU3, ETE7]; choose indices 0 and 1 (sum 6 ≤ 7).
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "all four cards are publicly held before choosing plays"
                    );
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-S3")),
            "Sukamon played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-C3")),
            "Chuumon played"
        );
        // ETE7 (not chosen) + OTHER went to the trash.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-E7"),
            "unplayed Etemon trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OTH"),
            "non-target trashed"
        );
    }

    // Over-cap subset (3 + 7 = 10 > 7) is rejected — the pick re-raises.
    #[test]
    fn rejects_over_cap_subset() {
        let reg = Registry::new(vec![&CARD, &SUKA3, &ETE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-044".into()];
        g.players[0].deck = vec!["T-E7".into(), "T-E7".into(), "T-E7".into(), "T-S3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // revealed candidates = [SUKA3(3), ETE7(7), ETE7(7), ETE7(7)] → picking SUKA3 + an ETE7 = 10 > 7.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision,
            "over-cap subset re-raises the pick"
        );
    }

    // Empty pick (Q2085 — choose none) is allowed; everything revealed is trashed.
    #[test]
    fn empty_pick_trashes_all() {
        let reg = Registry::new(vec![&CARD, &SUKA3, &CHUU3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-044".into()];
        g.players[0].deck = vec!["T-C3".into(), "T-S3".into(), "T-S3".into(), "T-S3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // MetalEtemon itself is on the battle area (the card just played from hand); the empty pick
        // means NO revealed card was played alongside it — the only battle Digimon is BT11-044.
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "only MetalEtemon itself is on the field"
        );
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT11-044"),
            "nothing extra played (empty pick)"
        );
        assert_eq!(c.players[0].trash.len(), 4, "all 4 revealed cards trashed");
    }

    // effects[1] [When Digivolving]: digivolving into MetalEtemon shares the same body.
    #[test]
    fn when_digivolving_reveals_and_plays() {
        static SRC5Y: CardDef = CardDef {
            number: "T-SRC5Y",
            name: "Src5y",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5Y, &SUKA3, &CHUU3, &ETE7, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5Y"]));
        g.players[0].hand = vec!["BT11-044".into()];
        // Extra top filler absorbs the §8-1-3 digivolve draw, so the reveal-top-4 order underneath
        // matches the [On Play] test: S3(o0), C3(o1), E7(o2), OTH(o3).
        g.players[0].deck = vec![
            "T-OTH".into(),
            "T-E7".into(),
            "T-C3".into(),
            "T-S3".into(),
            "T-OTH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-S3")),
            "Sukamon played via the [When Digivolving] box"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }
}
