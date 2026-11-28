//! ST17-11 Double Typhoon（ダブルタイフーン） — Green Option, play cost 3.
//! Effect: [Main] Reveal the top 3 cards of your deck. Add 1 green Digimon card and 1 such Tamer
//!         card among them to the hand. Return the rest to the bottom of the deck. Then, place this
//!         card in the battle area.
//!         [Main] ＜Delay＞ ・ You may play 1 [Terriermon] or [Lopmon] from your hand without paying
//!         the cost.
//! Inherited: (none)
//! Security: [Security] Suspend 2 of your opponent's Digimon. Then, place this card in the battle
//!           area.
//!
//! - reveal-add: pick ≤1 green Digimon AND ≤1 green Tamer among the top 3 (each mandatory if
//!   present, forced when one); the chosen offsets go to hand, the rest to the deck bottom
//!   (the owned reveal batch). The two card types are disjoint, so the picks never collide.

use crate::card_query::catalog::st17_11 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st17_11::GROUP_GREEN_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st17_11::GROUP_GREEN_TAMER;

use crate::decision::prompt::catalog::st17_11::DELAY_GATE;
use crate::decision::prompt::catalog::st17_11::REVEAL_PROMPT;

use crate::decision::prompt::catalog::st17_11::SECURITY_SUSPEND_PROMPT;

fn terriermon_or_lopmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_TERRIERMON) || d.matches_name(&query::NAME_EXACT_LOPMON)
}

fn main_reveal_add_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = top of deck = deck offset 0), so a single
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // "Add 1 green Digimon AND 1 such Tamer among them" — two disjoint groups, each mandatory when
            // present (min 1, capped at how many were revealed: none present ⇒ that group adds nothing).
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GREEN_DIGIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && d.printed_colors().contains(&Color::Green)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GREEN_TAMER.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Tamer
                            && d.printed_colors().contains(&Color::Green)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?; // chosen indices == deck offsets
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

const DELAY_PLAY_TERRIERMON_LOPMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the run's first
        // question.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the hand is read after the cost. The "you may play" is a secondary yes/no
            // (declining it still trashes the Option), so it is not an activation gate.
            play_one_card_from_zones_step(ctx, &[Zone::Hand], |card| terriermon_or_lopmon(&card))
        }),
    }),
};

fn security_suspend2_place(ctx: &Ctx) -> RunResult {
    // "Suspend 2 of your opponent's Digimon" (≤2 → take all available), then place in battle.
    let picks =
        ctx.pick_digimons_prompt(Filter::opponent_digimon(), 2, 2, &SECURITY_SUSPEND_PROMPT)?;
    let mut ops: Vec<Op> = Simultaneous::Suspend { targets: picks }.into_ops();
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-11",
    name: "ダブルタイフーン",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 2 of your opponent's Digimon. Then, place this card in the battle area.",
                "【セキュリティ】相手のデジモン2体をレストさせる。その後、このカードをバトルエリアに置く。",
                "【安全區】使對方2隻數碼寶貝休息。之後，將此卡片放置在戰鬥區。",
                "【安防】将对方的2只数码宝贝转换为休息状态。此后，将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 green Digimon card and 1 such Tamer card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の緑のデジモンカードとテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中綠色的數碼寶貝卡和馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中的1张绿色数码宝贝卡牌和1张绿色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ ・ You may play 1 [Terriermon] or [Lopmon] from your hand without paying the cost.",
                "【メイン】≪ディレイ≫・自分の手札から、「テリアモン」/「ロップモン」1枚をコストを支払わずに登場できる。",
                "【主要】《延遲》・從我方手牌中，1張「大耳獸」/「黑大耳獸」不需耗費消耗值即可登場。",
                "【主要】《延迟》\n·可以从我方的手牌中，不支付费用登场1张“梗犬兽”/“垂耳兔兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_add_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_TERRIERMON_LOPMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend2_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREENDIG: CardDef = CardDef {
        number: "T-GD",
        name: "Greendig",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREENDIG2: CardDef = CardDef {
        number: "T-GD2",
        name: "Greendig2",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREENTAM: CardDef = CardDef {
        number: "T-GT",
        name: "Greentam",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TERRIERMON: CardDef = CardDef {
        number: "ST17-02",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_reveals_adds_green_digimon_and_tamer_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &GREENDIG, &GREENTAM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-GD"])); // a green field card for the colour req
        g.players[0].hand = vec!["ST17-11".into()];
        // top 3 (tail = top): a green Tamer, a green Digimon, a filler — both green cards added.
        g.players[0].deck = vec!["T-F".into(), "T-GT".into(), "T-GD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // ONE combined ChooseGrouped popup over the revealed 3 (not two separate picks). Pick the
        // green Digimon (top, offset 0) + the green Tamer (offset 1); the filler (offset 2) is shown
        // but not eligible.
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseGrouped { groups, .. }) if groups.len() == 2
        ));
        r = e.answer_choice(Answer::Indices(vec![0, 1]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GT".to_string())
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-11")),
            "the Option was placed in the battle area"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-F".to_string()),
            "filler returned to deck bottom"
        );
    }

    #[test]
    fn main_grouped_pick_offers_a_real_choice_within_a_group() {
        // Top 3 = two green Digimon (offsets 0,1) + one green Tamer (offset 2): the greenDigimon
        // group has a real choice (pick 1 of 2), the greenTamer group is forced. One combined popup;
        // pick the offset-0 Digimon + the Tamer, leaving the offset-1 Digimon to the deck bottom.
        let reg = Registry::new(vec![&CARD, &GREENDIG, &GREENDIG2, &GREENTAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-GD"])); // green field card for the colour req
        g.players[0].hand = vec!["ST17-11".into()];
        // tail = top: top3 (top→down) = T-GD(o0), T-GD2(o1), T-GT(o2).
        g.players[0].deck = vec!["T-GT".into(), "T-GD2".into(), "T-GD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // The greenDigimon group lists BOTH digimon offsets (a real choice), greenTamer lists one.
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseGrouped {
                options, groups, ..
            }) => {
                assert_eq!(options.len(), 3);
                assert_eq!(groups[0].eligible, vec![0, 1]); // green Digimon: a choice
                assert_eq!(groups[1].eligible, vec![2]); // green Tamer: forced
            }
            other => panic!("expected ChooseGrouped, got {other:?}"),
        }
        r = e.answer_choice(Answer::Indices(vec![0, 2])); // pick the offset-0 Digimon + the Tamer
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GT".to_string())
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD2".to_string()),
            "the unchosen Digimon stayed in deck"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-GD2".to_string()),
            "unchosen Digimon returned to deck bottom"
        );
    }

    #[test]
    fn delay_plays_terriermon_from_hand_for_free() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100; // the Terriermon played by the ＜Delay＞ gets a fresh iid (≠ the option iid 1)
        g.players[0]
            .battle
            .push(stack_of(1, &["ST17-11"]).with_effect_placement()); // option already placed (prior turn)
        g.players[0].hand = vec!["ST17-02".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // gate: yes, play a Terriermon/Lopmon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick the Terriermon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "option trashed by ＜Delay＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-02"))
        );
        assert_eq!(c.memory, 5, "played for free");
    }

    #[test]
    fn security_suspends_two_then_places_in_battle() {
        // p0 attacks the player; p1's revealed [Security] suspends 2 of p0's (the resolver's
        // OPPONENT's) Digimon, then places the Option in p1's battle area. The two suspend targets
        // must therefore be on p0's side (iids 2/3); the attacker (iid 1) stays unsuspended here.
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // p0 attacker
        g.players[0].battle.push(stack_of(2, &["T-OPP"])); // p0 Digimon to be suspended
        g.players[0].battle.push(stack_of(3, &["T-OPP"])); // p0 Digimon to be suspended
        g.players[1].security = vec!["ST17-11".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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

            // the [Security] suspend-2 pick (the 2 non-attacking p0 Digimon).
            r = e.answer_choice(Answer::Iids(vec![2, 3]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-11"))
        );
    }

    // §15-7-4: declining the gate leaves the Option in play and plays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST17-11"]).with_effect_placement());
        g.players[0].hand = vec!["ST17-02".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "ST17-02"),
            "the Terriermon stayed in hand"
        );
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
