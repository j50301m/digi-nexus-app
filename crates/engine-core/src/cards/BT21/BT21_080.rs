//! BT21-080 Hiro Amanokawa（天ノ河宙） — Tamer / Red·Purple / play cost 4 / [Hero].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When effects place digivolution cards under any of your Digimon with [Gammamon] in
//!     their texts or the [Hero] trait, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q4592, §15-7, §4-23-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_080::SUSPEND_GATE;

/// Whether the host Digimon has [Gammamon] in its text or the [Hero] trait.
/// §4-23-2: a Digimon's text is its TOP card's own print. Q2080: a rename changes it.
fn host_gammamon_text_or_hero<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    top_card_def(game, registry, iid).is_some_and(|d| {
        crate::card_query::catalog::bt21_080::TEXT_GAMMAMON.matches(&d)
            || crate::card_query::catalog::bt21_080::TRAIT_EXACT_1.matches(&d)
    })
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const UNDER_PLACED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::UnderPlaced { host, .. } = ctx.event.clone() else {
            return false;
        };
        // "When EFFECTS place …" is UNQUALIFIED (not "your effects", cf. BT7-005/056 which say "your"), under
        // any of YOUR [Gammamon]-text / [Hero] Digimon. The N3 sweep only reaches this observer when the
        // placed-under host is on the controller's OWN side (it scans the host owner's board), so no `by`-gate
        // is needed — an OPPONENT's effect placing under your qualifying Digimon triggers this too.
        if !host_gammamon_text_or_hero(ctx.game, ctx.registry, host) {
            return false;
        }
        // §15-7 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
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
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-080",
    name: "天ノ河宙",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HERO],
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
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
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
                "[Your Turn] When effects place digivolution cards under any of your Digimon with [Gammamon] in their texts or the [Hero] trait, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のターン】「ガンマモン」の記述があるか特徴に「ヒーロー」を持つ自分のデジモンの進化元が効果で増えたとき、このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。",
                "【我方回合】我方有記載「伽馬獸」或擁有「英雄」特徵的數碼寶貝的進化元因效果而增加時，使此馴獸師休息，《1抽》、記憶體+1。",
                "【我方的回合】当我方记述有“伽马兽”或拥有“HERO”特征的数码宝贝的进化源因效果而增加时，可将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1。",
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
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &UNDER_PLACED_STAGES,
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

    /// A card with [Gammamon] in its TEXT but not in its name. Buried, it must NOT lend the
    /// carrier that text (§4-23-2).
    static TEXT_CARD: CardDef = CardDef {
        number: "BT21-028", // Siriusmon — on the [Gammamon] text list, not named for it
        name: "Zzzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    use super::*;

    // A [Gammamon]-name Digimon (has [Gammamon] in its text) — a legal host, and its own [Main] places
    // trash card 0 under itself to drive the AnyUnderPlaced observer.
    static GAMMA_HOST: CardDef = CardDef {
        number: "T-GH",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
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
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-080"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory - mem_before, 1, "+1 memory");
    }

    // [Your Turn]: placing under a [Gammamon]-text host → suspend the Tamer, draw 1, gain 1 memory.
    #[test]
    fn under_placed_on_gammamon_host_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &GAMMA_HOST, &UNDER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT21-080"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GH"], false)); // the [Gammamon]-text host
        g.players[0].trash = vec!["T-UND".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞");
        assert_eq!(c.memory - mem_before, 1, "+1 memory");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // [Your Turn]: placing under a NON-[Gammamon]/[Hero] host → no trigger (REVERT-PROOF host filter).
    #[test]
    fn under_placed_on_plain_host_no_trigger() {
        static PLAIN_HOST: CardDef = CardDef {
            number: "T-PH",
            name: "Plainhost",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
                            crate::OpData::PlaceTrashCardsUnder {
                                order: PlacementOrder::Choose,
                                player: ctx.controller,
                                host: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &UNDER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT21-080"], false));
        g.players[0].battle.push(inst(2, &["T-PH"], false)); // NOT [Gammamon]/[Hero]
        g.players[0].trash = vec!["T-UND".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "no draw (host is not [Gammamon]/[Hero])"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer not suspended"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-080".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-080")),
            "Hiro played from security for free"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Gammamon] printed on a buried digivolution
    /// card is that card's text, so this gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        // A Digimon whose [Main] places a trash card under the host at iid 2, so the N3 observer
        // fires on a real event while iid 2's own stack is what varies.
        static PLACER: CardDef = CardDef {
            number: "T-PLACE",
            name: "Placermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
                            crate::OpData::PlaceTrashCardsUnder {
                                order: PlacementOrder::Choose,
                                player: ctx.controller,
                                host: ctx.game.test_reference(2),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        fn drew(stack: &[&str]) -> bool {
            let reg = Registry::new(vec![&CARD, &TEXT_CARD, &UNDER, &PLAIN, &PLACER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 3;
            g.next_iid = 100;
            g.players[0].battle.push(inst(1, &["BT21-080"], false));
            g.players[0].battle.push(inst(2, stack, false));
            g.players[0].battle.push(inst(3, &["T-PLACE"], false));
            g.players[0].trash = vec!["T-UND".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            let before = g.players[0].hand.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            e.committed().players[0].hand.len() > before
        }
        assert!(
            !drew(&["BT21-028", "T-PLAIN"]),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(drew(&["T-PLAIN", "BT21-028"]), "the top prints it");
    }
}
