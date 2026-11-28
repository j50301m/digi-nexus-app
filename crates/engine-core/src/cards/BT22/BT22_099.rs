//! BT22-099 Kuremi Detective Agency（暮海探偵事務所） — Option / Black·Yellow / play cost 3 / [CS].
//! [Effect]
//!   While you have a [CS] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Main] Reveal the top 3 cards of your deck. Add 1 [CS] trait card among them to the hand. Return the
//!     rest to the bottom of the deck. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・Gain 2 memory.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q4970.

use crate::card_query::catalog::bt22_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_099::ADD_PICK;
use crate::decision::prompt::catalog::bt22_099::DELAY_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt22_099::TRAIT_EXACT_CS.matches(card)
}

/// "a [CS] trait card" — the reveal-add target (any card type).
fn cs_card(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_CS)
}

/// On-use `[Main]`: reveal top 3, add 1 [CS] card, rest to the deck bottom, then place this Option in
/// battle.
fn main_reveal_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, cs_card, &ADD_PICK)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

/// In-battle ＜Delay＞ payload: trash this Option (the §16-17 activation cost), then gain 2 memory.
const DELAY_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // On USE this second [Main] runs with `self_iid == None` (the Option isn't a field instance yet) —
        // the self-guard makes it a no-op there (ST21-14 idiom).
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: the §16-17 trash cost is the player's choice — the gate opens the run.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-099",
    name: "暮海探偵事務所",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 [CS] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「CS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「CS」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“CS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・Gain 2 memory.",
                "【メイン】≪ディレイ≫・メモリー+2。",
                "【主要】《延遲》・記憶體+2。",
                "【主要】《延迟》\n·内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static NON_CS: CardDef = CardDef {
        number: "T-NON",
        name: "Nonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: with the [CS] waiver on, reveal 3, add the [CS] card, rest to the deck bottom, place in battle.
    #[test]
    fn main_adds_cs_rest_to_bottom_and_places() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &NON_CS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-CSD")); // [CS] field card → waiver
        g.players[0].hand = vec!["BT22-099".into()];
        // Vec order = bottom → top: reveal sees T-CSD (offset 0), T-NON (1), T-FILL (2).
        g.players[0].deck = vec!["T-FILL".into(), "T-NON".into(), "T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CSD"),
            "the [CS] card added to hand"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-099"))
            .expect("the Option in the battle area");
        assert_eq!(opt.entered_turn, 1, "§16-17: the placing turn is recorded");
    }

    // ＜Delay＞ a turn after placement: ActivateMain trashes the Option and gains 2 memory.
    #[test]
    fn delay_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        // Placed on a prior turn (entered_turn 0 != turn_count 3 → the lock is open).
        g.players[0]
            .battle
            .push(inst(1, "BT22-099").with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the ＜Delay＞ gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 7, "gained 2 memory");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT22-099"));
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and gains no memory.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, "BT22-099").with_effect_placement());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "no memory gained");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
    }

    // [Security] (effect index 2): a checked Option is placed in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &NON_CS]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, "T-NON")); // attacker
        g.players[0].security = vec!["BT22-099".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-099".to_string()]),
            "the Option entered the battle area from security"
        );
    }
}
