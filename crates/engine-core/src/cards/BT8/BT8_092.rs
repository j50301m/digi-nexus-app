//! BT8-092 Yuji Musya（武者ユージ） — Black Tamer, play cost 3.
//! Effect: [Your Turn] When one of your Digimon with [X-Antibody] in its traits is moved from your
//!           breeding area to your battle area, ＜Draw 1＞ and gain 1 memory.
//!         [Your Turn] When one of your black Digimon with [X-Antibody] in its traits attacks, you
//!           may suspend this Tamer to place 1 card with [X-Antibody] in its traits from your hand
//!           under that Digimon as its bottom digivolution card.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §15-7, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_092::PLACE_PICK;
use crate::decision::prompt::catalog::bt8_092::SUSPEND_GATE;

/// "a card with [X-Antibody] in its traits" — the §A7 rule-trait view.
fn x_antibody(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_092::TRAIT_EXACT_1.matches(&d)
}

fn on_x_moves_to_battle(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] + "one of YOUR Digimon": the move is the controller's, on the controller's turn.
    if ctx.game.turn() != ctx.controller || owner != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "with [X-Antibody] in its traits" — the MOVED Digimon's current top.
    let has_x = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| x_antibody(&d));
    if !has_x {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    let is_black = ctx
        .game
        .effective_colors(ctx.registry, &attacker)
        .contains(&Color::Black);
    let has_x = top_card_def(ctx.game, ctx.registry, attacker)
        .is_some_and(|d| d.is_digimon() && x_antibody(&d));
    is_black && has_x
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked; only worth offering
        // with an [X-Antibody] hand card to place.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        let has_x_in_hand = ctx
            .game
            .own_hand()
            .iter()
            .any(|c| ctx.registry.get(c).is_some_and(|d| x_antibody(&d)));
        if !has_x_in_hand {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the hand card to place is chosen after the suspend was paid.
            let indices = ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Hand,
                CardFilter::any().with_trait(&crate::card_query::catalog::bt8_092::TRAIT_EXACT_1),
                1,
                1,
                &PLACE_PICK,
            )?;
            let Some(&hand_index) = indices.first() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardUnderAsDigivolution {
                    host: attacker,
                    hand_index,
                    bottom: true, // §4-4-2: "as its bottom digivolution card"
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-092",
    name: "武者ユージ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [X-Antibody] in its traits is moved from your breeding area to your battle area, gain 1 memory and ＜Draw 1＞.",
                "【自分のターン】特徴に「X抗体」を持つ自分のデジモンが育成エリアからバトルエリアに移動したとき、メモリー+1し、≪1ドロー≫。",
                "【我方回合】我方擁有「X抗體」特徵的數碼寶貝從育成區移動到戰鬥區時，記憶體+1，並《1抽》。",
                "【我方的回合】当我方拥有“X抗体”特征的数码宝贝从养成区中移动至战斗区时，内存值+1，《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your black Digimon with [X-Antibody] in its traits attacks, you may suspend this Tamer to place 1 card with [X-Antibody] in its traits from your hand under that Digimon as its bottom digivolution card.",
                "【自分のターン】特徴に「X抗体」を持つ黒の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から、特徴に「X抗体」を持つカード1枚を、そのデジモンの進化元の1番下に置ける。",
                "【我方回合】我方擁有「X抗體」特徵的黑色數碼寶貝攻擊時，使此馴獸師休息，從我方手牌中，1張擁有「X抗體」特徵的卡片可以放置在該數碼寶貝的進化元最下面。",
                "【我方的回合】当我方拥有“X抗体”特征的黑色数码宝贝攻击时，可将此驯兽师转换为休息状态，并从我方的手牌中将1张拥有“X抗体”特征的卡牌置于该数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigimonMovesToBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_x_moves_to_battle(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    // A black [X-Antibody] Digimon (the moved / attacking subject).
    static XBLACK: CardDef = CardDef {
        number: "T-XB",
        name: "XBlackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A black NON-[X-Antibody] Digimon (must NOT trigger either box).
    static BLACK_PLAIN: CardDef = CardDef {
        number: "T-BP",
        name: "Blackplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [X-Antibody] card in hand (the placement fodder).
    static XCARD: CardDef = CardDef {
        number: "T-XC",
        name: "Xcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A helper whose [Main] moves a breeding Digimon to battle (the BT5-044 idiom) — the cleanest way
    // to drive `Event::MovedToBattle` in a test (the same event the §6-4 breeding-phase move emits).
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // A weak Security Digimon (DP 1000) — the 2000-DP attacker beats it (§14-2) and survives, so the
    // placement-under can be observed afterward.
    static WEAK_SEC: CardDef = CardDef {
        number: "T-WS",
        name: "Weaksecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: an [X-Antibody] Digimon moves breeding→battle on your turn → gain 1 + draw 1.
    #[test]
    fn x_antibody_move_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &XBLACK, &MOVE_TRIGGER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-092"])); // Yuji
        g.players[0].battle.push(inst(3, &["T-TRIG"])); // the move driver
        g.players[0].breeding.push(inst(2, &["T-XB"])); // an X-Antibody Digimon in breeding
        g.players[0].deck = vec!["T-XB".into(); 2];
        let deck_before = 2;
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Digimon moved to battle"
        );
        assert_eq!(crate::memory_from(c, 0), mem_before + 1, "gained 1 memory");
        assert!(c.players[0].deck.len() < deck_before, "drew 1 card");
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // effect[0] negative: a NON-[X-Antibody] move does not trigger.
    #[test]
    fn non_x_move_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &BLACK_PLAIN, &MOVE_TRIGGER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-092"]));
        g.players[0].battle.push(inst(3, &["T-TRIG"]));
        g.players[0].breeding.push(inst(2, &["T-BP"])); // no X-Antibody
        g.players[0].deck = vec!["T-BP".into(); 2];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), mem_before, "no memory gained");
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
    }

    // effect[1]: attacking with a black [X-Antibody] Digimon → suspend Yuji, place an X card under it.
    #[test]
    fn black_x_attack_places_x_card_under() {
        let reg = Registry::new(vec![&CARD, &XBLACK, &XCARD, &WEAK_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-092"])); // Yuji (unsuspended)
        let mut atk = inst(2, &["T-XB"]); // black X-Antibody attacker (DP 2000)
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-XC".into()]; // an X-Antibody hand card
        // A 1000-DP Security Digimon the attacker beats, so iid 2 survives the security battle and the
        // placement-under can be observed.
        g.players[1].security = vec!["T-WS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick the X card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Yuji suspended"
        );
        let attacker = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            attacker.stack_bottom().map(String::as_str),
            Some("T-XC"),
            "X card placed at the bottom"
        );
        assert_eq!(
            attacker.stack_top().map(String::as_str),
            Some("T-XB"),
            "attacker still on top"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-XC"),
            "the X card left the hand"
        );
    }

    // effect[1] negative: a black NON-X attacker does not open the window.
    #[test]
    fn black_non_x_attack_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &BLACK_PLAIN, &XCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-092"]));
        let mut atk = inst(2, &["T-BP"]); // black but no X-Antibody
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-XC".into()];
        g.players[1].security = vec!["T-BP".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "a non-X attacker never opens the window");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &XBLACK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-XB"]));
        g.players[0].security = vec!["BT8-092".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-092")),
            "Yuji was played from security for free"
        );
    }
}
