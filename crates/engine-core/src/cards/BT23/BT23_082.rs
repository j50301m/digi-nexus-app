//! BT23-082 Makiko Date（伊達真希子） — Tamer / Yellow / play cost 3 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon with the [Beastkin],
//!     [Holy Beast], [Cherub] or [CS] trait, by returning this Tamer to the hand, you may play 1
//!     [Lopmon] or level 3 Digimon card with the [CS] trait from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! References: Q3663, §15-7, §15-7-5.

use crate::card_query::catalog::bt23_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_082::COST_GATE;
use crate::decision::prompt::catalog::bt23_082::PLAY_PICK;

/// "into a Digimon with the [Beastkin], [Holy Beast], [Cherub] or [CS] trait" — the new-top gate.
fn trigger_trait_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt23_082::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_082::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt23_082::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt23_082::TRAIT_EXACT_4.matches(&d))
}

/// "1 [Lopmon] or level 3 Digimon card with the [CS] trait" — the free-play hand target: a
/// §2-3-1-2 EXACT [Lopmon] name (`name_is`, so an `also_named` holder qualifies — but NOT
/// "Lopmon (X Antibody)", whose suffix is part of its printed name) OR a level-3 [CS] Digimon.
fn lopmon_or_lv3_cs(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_LOPMON.matches(&d)
            || (d.printed_level().equal_to(3)
                && crate::card_query::catalog::bt23_082::TRAIT_EXACT_4.matches(&d)))
}

/// `(hand index, card)` for each [Lopmon] / level-3 [CS] Digimon card in hand.
fn playable_hand_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lopmon_or_lv3_cs))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn]` (`When::WhenYouDigivolve`): your Digimon digivolved into a
/// [Beastkin]/[Holy Beast]/[Cherub]/[CS] Digimon → by returning this Tamer to the hand, play 1
/// [Lopmon] or level-3 [CS] Digimon card from hand for free.
const ON_TRAIT_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid: dvd, .. } = ctx.event.clone() else {
            return false;
        };
        if !top_card_def(ctx.game, ctx.registry, dvd).is_some_and(|d| trigger_trait_digimon(&d)) {
            return false;
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-5: whether the hand holds a playable card is the benefit's business — the pool is read
        // in the continuation, off the hand the return itself filled.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToHand),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, after the return — no slot
            // has to be predicted across it (this Tamer is not a candidate for itself).
            let cands = playable_hand_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(index, _)) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-082",
    name: "伊達真希子",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon with the [Beastkin], [Holy Beast], [Cherub] or [CS] trait, by returning this Tamer to the hand, you may play 1 [Lopmon] or level 3 Digimon card with the [CS] trait from your hand without paying the cost.",
                "【自分のターン】自分のデジモンが特徴に「獣人型」/「聖獣型」/「智天使型」/「CS」を持つデジモンに進化したとき、このテイマーを手札に戻すことで、自分の手札から、「ロップモン」か特徴に「CS」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】我方數碼寶貝進化成擁有「獸人型」/「聖獸型」/「智天使型」/「CS」特徵的數碼寶貝時，將此馴獸師放回手牌，從我方手牌中，1張「黑大耳獸」或擁有「CS」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】当我方数码宝贝进化成拥有“兽人型”/“圣兽型”/“智天使型”/“CS”特征的数码宝贝时，可将此驯兽师放回到手牌中，并可以从我方的手牌中，不支付费用登场1张“垂耳兔兽”或拥有“CS”特征的Lv.3数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_TRAIT_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 yellow base (the digivolve source of BEASTKIN4).
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Beastkin] Digimon digivolving over a yellow Lv.3 for 2.
    static BEASTKIN4: CardDef = CardDef {
        number: "T-BK4",
        name: "Beastkin4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon with NONE of the trigger traits.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The name branch: a [Lopmon] with NO [CS] trait.
    static LOPMON: CardDef = CardDef {
        number: "T-LOP",
        name: "ロップモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // The trait branch: a level-3 [CS] Digimon that is NOT named Lopmon.
    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "CS3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [Your Turn]: a [Beastkin] digivolve → return Makiko to the hand, play the level-3 [CS]
    // for free (the pick offered BOTH the [Lopmon] name branch and the level-3 [CS] trait branch).
    #[test]
    fn trait_digivolve_returns_tamer_and_plays_free() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &BASE3, &BEASTKIN4, &LOPMON, &CS3, &FILLER]);
            let mut g = main_game();
            g.players[0].battle.push(inst(1, &["BT23-082"]));
            g.players[0].battle.push(inst(2, &["T-B3"]));
            g.players[0].hand = vec!["T-BK4".into(), "T-LOP".into(), "T-CS3".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    // Candidates at run time: [T-LOP, T-CS3] — index 1 = the trait branch.
                    DecisionKind::ChooseCards { min, max, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(PLAY_PICK.text())
                        );
                        assert_eq!((min, max), (0, 1));
                        saw_benefit = true;
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert!(e.game().players[0].hand.iter().any(|x| x == "BT23-082"));
                        e.answer_choice(Answer::Indices(if accept { vec![1] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
            assert!(c.players[0].hand.iter().any(|x| x == "BT23-082"));
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 1),
                    "Makiko left the field (cost)"
                );
                assert!(
                    c.players[0].hand.iter().any(|x| x == "BT23-082"),
                    "…returned to the HAND"
                );
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-CS3")),
                    "the level-3 [CS] Digimon played for free (trait branch)"
                );
                assert!(
                    c.players[0].hand.iter().any(|x| x == "T-LOP"),
                    "the [Lopmon] (name branch, offered but not picked) stayed in hand"
                );
            } else {
                assert!(c.players[0].hand.iter().any(|x| x == "T-LOP"));
                assert!(c.players[0].hand.iter().any(|x| x == "T-CS3"));
                assert_eq!(c.players[0].battle.len(), 1);
            }
        }
    }

    // A digivolve into a Digimon with NONE of the four traits never offers the gate.
    #[test]
    fn non_trigger_trait_digivolve_no_offer() {
        let reg = Registry::new(vec![&CARD, &BASE3, &PLAIN4, &LOPMON, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-082"]));
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].hand = vec!["T-P4".into(), "T-LOP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::Idle,
            "no trigger trait → no gate"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Makiko stays"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LOP"),
            "nothing played"
        );
    }

    // §15-7-5: with no playable card in hand the free play cannot happen, but the return is still
    // offered and still paid — putting this Tamer back in hand is worth doing on its own.
    #[test]
    fn the_cost_gate_is_offered_with_no_playable_hand_card() {
        let reg = Registry::new(vec![&CARD, &BASE3, &BEASTKIN4, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-082"]));
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].hand = vec!["T-BK4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to play");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — Makiko left the field"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT23-082"),
            "she went back to the hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // "[Lopmon]" is a §2-3-1-2 BARE bracket, so the real BT16-067 "Lopmon (X Antibody)"
    // is NOT a [Lopmon] — and it carries [Beast]/[X-Antibody], not [CS], so it fails the other
    // branch too. Holding only the X form is holding no candidate. Uses the REAL registry entry, so
    // re-adding its `also_named` turns this red.
    #[test]
    fn lopmon_x_antibody_is_not_a_bare_bracket_lopmon() {
        use crate::cards::card_bt16_067::CARD as LOPMON_X;
        // Engine first, so a re-implanted alias fails HERE (on observable behaviour)
        // instead of short-circuiting on the name assertions moved below.
        let reg = Registry::new(vec![&CARD, &BASE3, &BEASTKIN4, &LOPMON_X, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-082"]));
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].hand = vec!["T-BK4".into(), "BT16-067".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT16-067"),
            "the X form is not a candidate → it was never played"
        );

        assert!(
            !crate::test_name_is(&LOPMON_X, "ロップモン"),
            "exact name does not match"
        );
        assert!(
            crate::test_name_contains(&LOPMON_X, "ロップモン"),
            "but §2-3-1-3 still would"
        );
        assert!(
            !lopmon_or_lv3_cs(LiveCard::loose(&LOPMON_X)),
            "so neither branch of the free-play filter takes it"
        );
        assert!(
            lopmon_or_lv3_cs(LiveCard::loose(&LOPMON)),
            "a plain [Lopmon] still qualifies"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-082"]));
        g.players[1].battle.push(inst(9, &["T-B3"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-B3"]));
        g.players[0].security = vec!["BT23-082".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-082")),
            "Makiko Date played from security for free"
        );
    }
}
