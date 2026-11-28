//! ST20-14 Our Courage United（勇気をひとつに） — Black Option, play cost 3, [ADVENTURE].
//! Effect: While you have a Digimon or Tamer with the [ADVENTURE] trait on the field, you can
//!         ignore this card's color requirements.
//!         [Main] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, place this card in the battle
//!         area.
//!         [All Turns] When any of your level 5 or higher Digimon would leave the battle area,
//!         ＜Delay＞. (By trashing this card after the placing turn, activate the effect.)
//!         ・You may play 1 level 5 or lower Digimon card with the [ADVENTURE] trait from your
//!         hand without paying the cost.
//! Inherited: (none)
//! Security: [Security] Place this card in the battle area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_14::DELAY_GATE;
use crate::decision::prompt::catalog::st20_14::DELAY_PICK;

fn adventure_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer())
        && adventure(d, &crate::card_query::catalog::st20_14::TRAIT_EXACT_1)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    adventure_digimon_or_tamer(card)
}

/// On-use `[Main]`: ＜Draw 2＞, then place this card in the battle area.
fn main_draw_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 2,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// The in-battle ＜Delay＞, fired as an M7 `When::WouldLeaveBoard` board observer.
/// "1 level 5 or lower Digimon card with the [ADVENTURE] trait from your hand", as (index, card).
fn delay_hand_cands(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && adventure(&d, &crate::card_query::catalog::st20_14::TRAIT_EXACT_1)
                    && d.printed_level().matches(|l| l <= 5)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

const DELAY_WHEN_YOUR_LV5_LEAVES_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            (true)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon && d.level().matches(|level| level >= 5))
                })
        }) {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §16-17: trashing this card is the ＜Delay＞ activation cost. The leave proceeds regardless
        // (an observer never prevents it).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the hand is read after the cost was paid.
            let cands = delay_hand_cands(ctx);
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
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
    number: "ST20-14",
    name: "勇気をひとつに",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ADVENTURE],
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
                "【安防】此卡牌置于战斗区。",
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
                "[Main] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, place this card in the battle area.",
                "【メイン】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、このカードをバトルエリアに置く。",
                "【主要】《2抽》（從我方的卡組中抽取2張卡片）。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your level 5 or higher Digimon would leave the battle area, ＜Delay＞. (By trashing this card after the placing turn, activate the effect.)・You may play 1 level 5 or lower Digimon card with the [ADVENTURE] trait from your hand without paying the cost.",
                "【お互いのターン】Lv.5以上の自分のデジモンがバトルエリアを離れるとき、≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）。・自分の手札から、特徴に「アドベンチャー」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方Lv.5以上的數碼寶貝即將離開戰鬥區時，《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮效果）。・從我方手牌中，1張擁有「大冒險」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方Lv.5或更高等级的数码宝贝将要离开战斗区时，《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）。\n·可以从我方的手牌中，不支付费用登场1张拥有“大冒险”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_then_place(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_WHEN_YOUR_LV5_LEAVES_STAGES,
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

    // A non-black [ADVENTURE] Tamer: satisfies ONLY the waiver, never the black colour req.
    static ADVTAMER: CardDef = CardDef {
        number: "T-ADVT",
        name: "Adventure Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.5 [ADVENTURE] Digimon — the observed leaver.
    static ADV5: CardDef = CardDef {
        number: "T-ADV5",
        name: "Advfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.4 [ADVENTURE] Digimon — below the Lv.5 observer gate.
    static ADV4: CardDef = CardDef {
        number: "T-ADV4",
        name: "Advfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // The Lv.3 [ADVENTURE] Digimon the ＜Delay＞ plays from hand.
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A plain (no trait, non-black) Digimon — never satisfies waiver or colour req.
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The opponent's big attacker (deletes ADV5 in battle).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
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

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &ADVTAMER, &ADV5, &ADV4, &ADV3, &PLAIN3, &BIG, &FILLER,
        ])
    }

    // Waiver on (a red [ADVENTURE] Tamer, no black field card) → the black Option is usable;
    // the [Main] draws 2 and the card lands in the battle area (same-turn locked).
    #[test]
    fn waiver_on_main_draws_two_and_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADVT"));
        g.players[0].hand = vec!["ST20-14".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "use cost 3 paid");
        assert_eq!(c.players[0].hand.len(), 2, "＜Draw 2＞");
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST20-14"))
            .expect("the Option should be in the battle area");
        assert_eq!(
            opt.entered_turn, 1,
            "§16-17 lock: the placing turn_count is recorded"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "ST20-14"));
    }

    // No [ADVENTURE] card and no black field card → the colour requirement stands; the use
    // is illegal (a no-op).
    #[test]
    fn no_waiver_without_adventure_card_cannot_use() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-PLN3")); // red, trait-less
        g.players[0].hand = vec!["ST20-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the use was a no-op");
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // M7 observer, a turn AFTER placement: the opponent battle-deletes our Lv.5 [ADVENTURE]
    // Digimon → the placed Option asks its labeled gate; yes → trash it, play the Lv.≤5
    // [ADVENTURE] Digimon from hand for free — and the deletion still happens.
    #[test]
    fn delay_observer_plays_adventure_digimon_and_leave_still_happens() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — fires on the opponent's turn too
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "ST20-14").with_effect_placement()); // placed a previous turn (lock cleared)
        let mut adv5 = inst(2, "T-ADV5");
        adv5.suspended = true; // a legal §11-2-7-1 attack target
        g.players[0].battle.push(adv5);
        g.players[0].hand = vec!["T-ADV3".into()];
        g.players[1].battle.push(inst(9, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if matches!(d.kind, DecisionKind::Optional { .. }) {
                assert_eq!(
                    e.decision()
                        .unwrap()
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(label.as_ref()),
                    Some(DELAY_GATE.text()),
                    "the gate is labeled"
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        label.as_ref(),
                        Some(DELAY_GATE.text()),
                        "the gate is labeled"
                    );
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(label.as_ref(), Some(DELAY_PICK.text()));
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the observed leave still happened (the Lv.5 was deleted)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ADV5"),
            "the deleted Digimon is in the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST20-14"),
            "the ＜Delay＞ activation cost trashed the Option"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-ADV3".to_string()])
            .expect("the Lv.3 [ADVENTURE] Digimon was played for free");
        assert!(played.played_this_turn);
        assert!(c.players[0].hand.is_empty(), "played from the hand");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the attacker survived the battle"
        );
    }

    // §16-17: the turn the Option was placed, the ＜Delay＞ can't activate — no prompt.
    #[test]
    fn same_turn_placement_never_prompts() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 50;
        let mut opt = inst(1, "ST20-14").with_effect_placement();
        opt.entered_turn = 2; // placed THIS turn (== g.turn_count)
        g.players[0].battle.push(opt);
        let mut adv5 = inst(2, "T-ADV5");
        adv5.suspended = true;
        g.players[0].battle.push(adv5);
        g.players[0].hand = vec!["T-ADV3".into()];
        g.players[1].battle.push(inst(9, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "no ＜Delay＞ offer the placing turn"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays in the battle area"
        );
    }

    // §16-17 regression: a `[Main]`-placed copy is activatable on the opponent's IMMEDIATELY
    // following turn — the card's prime use. A `played_this_turn`-only lock (cleared at the
    // OWNER's unsuspend) stays on through that whole turn; `entered_turn != turn_count` opens
    // exactly one game turn after placement.
    #[test]
    fn delay_opens_on_the_opponents_turn_right_after_main_placement() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADVT")); // [ADVENTURE] waiver for the black colour req
        let mut adv5 = inst(2, "T-ADV5");
        adv5.suspended = true; // only p0's own unsuspend phase would wake it
        g.players[0].battle.push(adv5);
        g.players[0].hand = vec!["ST20-14".into(), "T-ADV3".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the [Main] ＜Draw 2＞
        g.players[1].battle.push(inst(9, "T-BIG"));
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()]; // p1's start-of-turn draw
        let mut e = Engine::new(g, &reg);
        // p0's [Main] placement (turn_count 2), then pass — p1's turn (turn_count 3) begins.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // no offer belongs in the turn hand-off
        }
        assert_eq!(e.committed().turn, 1, "p1 is the turn player now");
        // p1 battle-deletes p0's Lv.5 → the placed Option's ＜Delay＞ must prompt NOW.
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (label.as_ref() == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if label.as_ref() == Some(&DELAY_GATE) => {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "§16-17: the lock opens on the very next turn, the opponent's included"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST20-14"),
            "the activation trashed the Option"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ADV3".to_string()]),
            "the free play happened on the opponent's turn"
        );
    }

    // A Lv.4 leave is below the observer's gate — no prompt.
    #[test]
    fn lv4_leave_never_prompts() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "ST20-14").with_effect_placement());
        let mut adv4 = inst(2, "T-ADV4");
        adv4.suspended = true;
        g.players[0].battle.push(adv4);
        g.players[0].hand = vec!["T-ADV3".into()];
        g.players[1].battle.push(inst(9, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "a Lv.4 leave is out of scope"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was not consumed"
        );
    }

    // [Security]: the revealed card lands in its owner's battle area (no draw, not trashed).
    #[test]
    fn security_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADV3"));
        g.players[1].security = vec!["ST20-14".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST20-14")),
            "placed in p1's battle area"
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "ST20-14"));
        assert_eq!(c.players[1].deck.len(), 2, "the [Security] box has no draw");
    }

    // §15-7-5 (ruling 99): the ＜Delay＞ trash cost is payable, so the gate is offered even with no
    // [ADVENTURE] Digimon in hand to play. Opting in really trashes the Option, the play half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_delay_gate_is_offered_with_nothing_to_play() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "ST20-14").with_effect_placement());
        let mut adv5 = inst(2, "T-ADV5");
        adv5.suspended = true;
        g.players[0].battle.push(adv5);
        g.players[0].hand = vec!["T-PLN3".into()]; // no [ADVENTURE] Digimon in hand
        g.players[1].battle.push(inst(9, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST20-14"),
            "the cost really was paid — the Option is in the trash"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLN3"),
            "nothing was played from hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = registry();
            let mut g = crate::cards::common::choice_obligation_game(-5, 50);
            g.turn = 1;
            g.players[0]
                .battle
                .push(inst(1, "ST20-14").with_effect_placement());
            let mut victim = inst(2, "T-ADV5");
            victim.suspended = true;
            g.players[0].battle.push(victim);
            g.players[0].hand = vec!["T-ADV3".into()];
            g.players[1].battle.push(inst(9, "T-BIG"));
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 9,
                    target: crate::AttackTargetData::Digimon(2),
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DELAY_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "ST20-14"));
            assert!(c.players[seat].battle.iter().all(|i| i.iid != 2));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-ADV3"));
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .all(|i| i.stack_top().map(String::as_str) != Some("T-ADV3"))
            );
        }
    }
}
