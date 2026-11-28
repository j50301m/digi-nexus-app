//! BT6-044 Dynasmon（デュナスモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Holy Warrior]/[Royal Knight], Data.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [When Digivolving] You may trash the top card of your security stack to reveal the top 6
//!         cards of your deck. Add up to 2 level 6 or lower Digimon cards among them to your hand.
//!         Trash the remaining cards.
//!         [All Turns][Once Per Turn] When a card is removed from your security stack, if you have 3
//!         or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck
//!         on top of your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1428, Q1429, Q1430, Q1431, Q1432, §15-14-1, §15-7, §15-8-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_044::ADD_PICK;
use crate::decision::prompt::catalog::bt6_044::REVEAL_GATE;

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REVEAL_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // Build the revealed candidates (offset 0 = deck top) that are Lv.≤6 Digimon, then pick
            // up to 2 (mass pick, no separate gate). §15-7-2: only once the security card really
            // went to the trash.
            Ok(Outcome::reveal(
                p,
                6,
                RevealRemainder::Trash,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    let to_hand_offsets = pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        |d| d.is_digimon_card() && d.is_level_at_most(6),
                        0,
                        2,
                        &ADD_PICK,
                    )?;
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(to_hand_offsets)],
                        rest: RevealRemainder::Trash,
                    }]))
                },
            ))
        }),
    }),
};

fn on_security_removed_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&p) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    // "if you have 3 or fewer security cards" — read AFTER the removal (the trigger fires post-removal).
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-044",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is removed from your security stack, if you have 3 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【お互いのターン】［ターンに1回］自分のセキュリティが減ったとき、自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若我方安全區有3張卡片以下，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若我方持有的安防卡牌不多于3张，《恢复+1《卡组》》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may trash the top card of your security stack to reveal the top 6 cards of your deck. Add up to 2 level 6 or lower Digimon cards among them to your hand. Trash the remaining cards.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、自分のデッキの上から6枚オープンする。その中のLv.6以下のデジモンカード2枚までを手札に加える。残ったカードは破棄する。",
                "【進化時】從我方安全區最上面廢除1張卡片，並從我方卡組最上面翻開6張卡片。將其中至多2張Lv.6以下的數碼寶貝卡加入手牌。廢除其餘卡片。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，并翻开我方卡组最上方的6张卡牌。将其中最多2张等级不高于Lv.6的数码宝贝卡牌加入手牌，剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL5: CardDef = CardDef {
        number: "T-YEL5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DIG6: CardDef = CardDef {
        number: "T-DIG6",
        name: "Dig6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [When Digivolving]: opt in → trash the security top, reveal 6, add 2 Lv.≤6 Digimon, trash the
    // rest. Crucially the security trash drops the controller to ≤3 → effect[1]'s ＜Recovery +1＞ also
    // fires (Q1430), refilling 1 from the deck.
    #[test]
    fn when_digivolving_reveals_and_recovery_chains() {
        let reg = Registry::new(vec![&CARD, &YEL5, &DIG6, &OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-YEL5"])); // digivolve source
        g.players[0].hand = vec!["BT6-044".into()];
        // Deck top→down (8 cards). The §8-1-3 digivolve bonus draw takes the very top card FIRST
        // (a filler, so it doesn't inflate the DIG6 count); the [When Digivolving] reveal then looks
        // at the next 6 — the two Lv.6 Digimon at offsets 0/1 (added to hand) + an Option/fillers
        // (trashed). The bottom card stays below the revealed 6, so ＜Recovery +1＞ has a card to move
        // onto security afterwards (an all-consumed deck would make Recovery a silent no-op).
        g.players[0].deck = vec![
            "T-FILL".into(), // index 0 = bottom — the ＜Recovery +1＞ card (not revealed)
            "T-OPT".into(),  // reveal offset 5
            "T-FILL".into(), // reveal offset 4
            "T-FILL".into(), // reveal offset 3
            "T-OPT".into(),  // reveal offset 2
            "T-DIG6".into(), // reveal offset 1
            "T-DIG6".into(), // reveal offset 0 (new top after the bonus draw)
            "T-FILL".into(), // index 7 = the §8-1-3 bonus-draw card (taken first)
        ];
        g.players[0].security = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ]; // 4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // add both Lv.6
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Two Lv.6 Digimon added to hand (hand had only Dynasmon, now stacked).
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-DIG6").count(),
            2,
            "added 2 level 6 Digimon"
        );
        // Security: started 4, trashed 1 (→3), then ＜Recovery +1＞ refilled 1 (→4).
        assert_eq!(c.players[0].security.len(), 4, "trash 1 then Recovery +1");
        // The remaining revealed (the Option + 1 filler) went to the trash.
        assert!(c.players[0].trash.iter().any(|x| x == "T-OPT"));
    }

    // [When Digivolving] Q1429: with an empty security stack the cost can't be paid → not offered.
    #[test]
    fn when_digivolving_not_offered_without_security() {
        let reg = Registry::new(vec![&CARD, &YEL5, &DIG6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-YEL5"]));
        g.players[0].hand = vec!["BT6-044".into()];
        // A filler on top is the §8-1-3 bonus-draw card (so a DIG6 in hand can only come from the
        // reveal); the DIG6s sit below where the (skipped) reveal would have looked.
        g.players[0].deck = vec![
            "T-DIG6".into(),
            "T-DIG6".into(),
            "T-DIG6".into(),
            "T-FILL".into(),
        ];
        g.players[0].security = vec![]; // empty
        let mut e = Engine::new(g, &reg);
        // No gate (security empty) → the digivolve completes with no reveal.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        // No reveal happened: no DIG6 entered the hand (only the §8-1-3 filler draw did).
        assert!(e.committed().players[0].hand.iter().all(|x| x != "T-DIG6"));
    }
}
