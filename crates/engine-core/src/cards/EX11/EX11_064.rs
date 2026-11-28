//! EX11-064 Altea（アルテア） — Tamer / Black·Blue / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [On Play] Flip your opponent's top face-down security card face up.
//!   [Your Turn] When one of your [Cyborg] or [Machine] trait Digimon attacks, by suspending this
//!     Tamer, that Digimon may digivolve into a [Cyborg] or [Machine] trait Digimon card in the hand.
//!     For each of your opponent's face-up security cards, reduce this effect's digivolution cost by 1.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5928/Q5929/Q5930/Q5931 — the [On Play] flip makes the opponent's top security card face up: it
//!     stays revealed but is otherwise a normal security card (checks / [Security] triggers / a
//!     shuffle re-hides it).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_064::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_064::DIGIVOLVE_PICK;

/// "[Cyborg] or [Machine] trait" — exact trait match.
fn cyborg_or_machine(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_064::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_064::TRAIT_EXACT_2.matches(&d)
}

/// "a [Cyborg] or [Machine] trait Digimon card" — the digivolve-into hand candidate.
fn cyborg_machine_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && cyborg_or_machine(&d)
}

/// effect[0] `[Start of Your Main Phase]`: gain 1 memory if the opponent has a Digimon.
fn start_of_main_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// effect[1] `[On Play]`: flip the opponent's top face-down security card face up.
fn on_play_flip_security(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::FlipSecurityFaceUp {
        player: opp,
    }]))
}

/// A [Cyborg]/[Machine] hand Digimon card `host` can normally digivolve into, by hand index.
fn digivolve_targets(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex11_064::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &cyborg_machine_digimon_card,
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// effect[2] `[Your Turn]`: when your [Cyborg]/[Machine] Digimon attacks, by suspending this Tamer,
/// that Digimon may digivolve into a [Cyborg]/[Machine] hand card (cost −1 per opp face-up security).
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let host = attacker.clone();
    crate::find_instance(ctx.game, &host).is_some_and(|(o, _)| o == ctx.controller)
        && top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| cyborg_or_machine(&d))
}

const ON_CYBORG_MACHINE_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { iid: _host, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-2 the suspend cost must be payable; "may digivolve …" is optional (labeled gate first).
        // §15-7-5: whether the hand holds a legal digivolve target is read after the cost is paid.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: host, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            // Select from the board left by the suspension payment.
            let cands = digivolve_targets(ctx, host.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            // "For each of your opponent's face-up security cards, reduce this effect's digivolution
            // cost by 1."
            let payment = ctx.live_digivolve_payment(|ctx| {
                ctx.game.security_face_up(1 - ctx.controller).count() as u32
            });
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: host,
                hand_index,
                payment,
                requirements: crate::effect_evolution::catalog::ex11_064::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-064",
    name: "アルテア",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Flip your opponent's top face-down security card face up.",
                "【登場時】相手の裏向きのセキュリティを上から1枚表向きにする。",
                "【登場時】從對方背面朝上的安全區最上面將1張卡片翻成正面朝上。",
                "【登场时】将对方安防区最上方1张正面朝下的卡牌变为正面朝上。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your [Cyborg] or [Machine] trait Digimon attacks, by suspending this Tamer, that Digimon may digivolve into a [Cyborg] or [Machine] trait Digimon card in the hand. For each of your opponent's face-up security cards, reduce this effect's digivolution cost by 1.",
                "【自分のターン】特徴に「サイボーグ型」/「マシーン型」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、そのデジモンを手札の特徴に「サイボーグ型」/「マシーン型」を持つデジモンカードに進化できる。相手の表向きのセキュリティ1枚ごとに、この効果で支払う進化コスト-1。",
                "【我方回合】我方擁有「生化型」/「機械型」特徵的數碼寶貝攻擊時，使此馴獸師休息，該數碼寶貝可以進化成手牌中擁有「生化型」/「機械型」特徵的數碼寶貝卡。對方安全區每有1張正面朝上的卡片，以此效果耗費進化消耗值-1。",
                "【我方的回合】当我方拥有“改造型”/“机械型”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以将该数码宝贝进化成手牌中拥有“改造型”/“机械型”特征的数码宝贝卡牌。对方每持有1张正面朝上的安防卡牌，通过此效果需支付的进化费用-1。",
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
                run: |ctx| start_of_main_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_flip_security(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_CYBORG_MACHINE_ATTACK_STAGES,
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

    // A your [Cyborg] Lv.4 attacker with a printed Lv.3 line (the digivolve host).
    static CYBORG4: CardDef = CardDef {
        number: "T-CY4",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A [Machine] Lv.5 digivolve-INTO hand card (accepts a Blue Lv.4 source).
    static MACHINE5: CardDef = CardDef {
        number: "T-MC5",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::MACHINE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[1] [On Play]: flip the opponent's top face-down security card face up.
    #[test]
    fn on_play_flips_opponent_top_security_face_up() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-064".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1]
                .security
                .last()
                .is_some_and(|s| s.faceup),
            "the opponent's top security card was flipped face up"
        );
    }

    // [Start of Your Main Phase] (effect index 0): gain 1 memory, but only while the opponent has a
    // Digimon.
    #[test]
    fn start_of_main_gains_only_with_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let setup = |opp_has: bool| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // advancing out of Breeding opens Main
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX11-064"], false));
            if opp_has {
                g.players[1].battle.push(inst(10, &["T-OPP"], false));
            }
            g
        };
        let mut e = Engine::new(setup(true), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(
            e.committed().memory,
            4,
            "opponent has a Digimon → +1 memory"
        );
        let mut e = Engine::new(setup(false), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3, "no opponent Digimon → no gain");
    }

    // effect[2] (index 2) end-to-end: the [Cyborg] attacker really digivolves mid-attack, paying the
    // line's 4 minus 1 for the opponent's single face-up security card.
    #[test]
    fn attack_digivolve_end_to_end_with_faceup_discount() {
        // Synthetic immediate processing makes the count change after the card's own choice.
        static CHANGER: CardDef = CardDef {
            number: "T-LIVE-CHANGER",
            name: "Changer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::FlipSecurityFaceUp { player: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for immediate in [false, true] {
            let mut defs: Vec<&'static CardDef> = vec![&CARD, &CYBORG4, &MACHINE5, &SEC];
            if immediate {
                defs.push(&CHANGER);
            }
            let reg = Registry::new(defs);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["EX11-064"], false)); // Altea, unsuspended
            g.players[0].battle.push(inst(2, &["T-CY4"], false)); // the [Cyborg] attacker
            g.players[0].hand = vec!["T-MC5".into()];
            g.players[0].deck = vec!["T-SEC".into(); 3]; // §8-1-3 digivolve draw
            g.players[1].security =
                vec![SecCard::up("T-SEC".into()), SecCard::down("T-SEC".into())];
            g.players[1].deck = vec!["T-SEC".into(); 3];
            if immediate {
                g.players[0]
                    .battle
                    .push(Instance::new(29, vec![CHANGER.number.into()]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            });
            while r == StepResult::AwaitDecision {
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .is_some_and(|i| i.suspended)
                        );
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "Altea suspended as the cost"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .and_then(|i| i.stack_top())
                    .map(String::as_str),
                Some("T-MC5"),
                "the attacker digivolved mid-attack"
            );
            assert_eq!(
                c.memory,
                8 - if immediate { 2 } else { 3 },
                "line cost 4 − 1 (the opponent's single face-up security card)"
            );
        }
    }

    // §15-7-5 (裁決 99): the hand digivolve target is the BENEFIT, so an empty hand does not close
    // the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_digivolve_target() {
        let reg = Registry::new(vec![&CARD, &CYBORG4, &MACHINE5, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-064"], false)); // Altea (unsuspended)
        g.players[0].battle.push(inst(2, &["T-CY4"], false)); // the [Cyborg] attacker
        g.players[0].hand = vec![]; // nothing to digivolve into
        g.players[1].security = vec![SecCard::up("T-SEC".into())];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-064".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = flatten_paid(&ctx, CARD.effects[2].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
            "the suspend cost is still paid, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::EffectDigivolveFromHand { .. })),
            "…and no digivolution happened, got {ops:?}"
        );
    }

    // REVERT-PROOF: a NON-[Cyborg]/[Machine] attacker does NOT fire the box.
    #[test]
    fn non_cyborg_machine_attacker_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &MACHINE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-064"], false));
        g.players[0].battle.push(inst(2, &["T-OPP"], false)); // a NON-[Cyborg]/[Machine] attacker
        g.players[0].hand = vec!["T-MC5".into()];
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-064".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 2,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenYouAttack,
            None,
            None,
            None,
            &no,
            0,
        );
        let Some(EffectCondition::AtTrigger(qualifies)) = CARD.effects[2].condition else {
            panic!("attack qualification must be evaluated when triggered");
        };
        assert!(
            !qualifies(&ctx),
            "a non-[Cyborg]/[Machine] attacker never triggers"
        );
    }

    // [Security]: a checked Altea is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["EX11-064".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-064")),
            "the Tamer played from security for free"
        );
    }
}
