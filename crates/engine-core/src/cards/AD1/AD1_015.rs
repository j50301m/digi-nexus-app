//! AD1-015 Beowolfmon（ベオウルフモン） — Digimon / Yellow / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable /
//!   [Warrior].
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Koji Minamoto] w/2 or more [Hybrid] trait
//!           cards under: Cost 3
//!         ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//!         [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the
//!           turn.
//!         [End of Attack] [On Deletion] You may play 1 yellow, black or purple Tamer card with
//!           inherited effects from your hand or trash without paying the cost. Then, by placing 1
//!           [Hybrid] or [Ten Warriors] trait card from your hand under this Digimon or your
//!           Tamers, ＜Draw 2＞.
//! Inherited: [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Security: (none)
//! Q&A: Q6083 — the part after "then" (the place → ＜Draw 2＞) can be processed WITHOUT playing a
//!   Tamer. Q6909 — the Tamer digivolves as-is (not treated as a digivolving Digimon; a "Digimon
//!   can't digivolve" lock doesn't block it). Q6910 — the §8-1-3 digivolution bonus draw IS
//!   performed. Q6911 — digivolving from a Tamer played THIS turn does NOT allow attacking this
//!   turn (no ＜Rush＞). Q6912-6914 — the
//!   Tamer becomes a normal digivolution card (its inherited box is gained, its security box not).
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_015::DEBUFF_PICK;
use crate::decision::prompt::catalog::ad1_015::PLACE_DEST;
use crate::decision::prompt::catalog::ad1_015::PLACE_GATE;
use crate::decision::prompt::catalog::ad1_015::PLACE_PICK;
use crate::decision::prompt::catalog::ad1_015::PLAY_GATE;

/// "[Hybrid] trait card" — the ＜Hybrid＞ FORM counts as the trait (BT18-018 idiom).
fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_015::TRAIT_EXACT_1.matches(&d)
}

/// "[Hybrid] or [Ten Warriors] trait card" (BT7-088 idiom + the form read).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_015::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ad1_015::TRAIT_EXACT_2.matches(&d)
}

/// "yellow, black or purple Tamer card with inherited effects".
fn ybp_tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Yellow | Color::Black | Color::Purple))
        && has_inherited_effects(d)
}

/// `[When Digivolving]` / `[When Attacking]` (printed AND inherited, mandatory): 1 opponent
/// Digimon gets −4000 DP for the turn.
fn give_minus_4000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[End of Attack]` / `[On Deletion]` (shared run): optional free Y/B/P Tamer play, then (Q6083:
/// even without the play) the optional place-1-hybrid-under cost → ＜Draw 2＞.
static PLAY_PLACE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(common::pick_free_play_from_zones_offered(
            ctx,
            &[Zone::Hand, Zone::Trash],
            ybp_tamer_with_inherited,
            &PLAY_GATE,
        )?
        .into_iter()
        .collect())
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: hybrid_or_ten_warriors,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&PLACE_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.game
                        .battle(ctx.controller)
                        .filter(|i| {
                            Some(i.iid()) == ctx.self_iid.clone()
                                || ctx
                                    .game
                                    .live_top(ctx.registry, &i.iid())
                                    .is_some_and(|d| d.is_tamer())
                        })
                        .map(|i| i.iid())
                        .collect()
                },
                prompt: &PLACE_DEST,
                auto_single: false,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "AD1-015",
    name: "ベオウルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    // SDC: onto a [Koji Minamoto] with ≥2 [Hybrid]-trait under-cards, memory cost 3 (the Tamer is
    // treated as the Lv.4 source; the fixed-Memory arm never reads `level`).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 4,
        },
        names: &["源輝二"],

        cost: SpiritCost::Memory(3),
        min_under_cards: 2,
        under_pred: Some(is_hybrid_card),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【進化時】【アタック時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【進化時】【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【进化时】【攻击时】直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [On Deletion]",
                "【アタック終了時】【消滅時】",
                "【攻擊結束時】【消滅時】",
                "【攻击结束时】【消灭时】",
            )),
            text: PromptText::new(
                "[End of Attack] [On Deletion] You may play 1 yellow, black or purple Tamer card with inherited effects from your hand or trash without paying the cost. Then, by placing 1 [Hybrid] or [Ten Warriors] trait card from your hand under this Digimon or your Tamers, ＜Draw 2＞.",
                "【アタック終了時】【消滅時】自分の手札/トラッシュから、進化元効果を持つ黄/黒/紫のテイマーカード1枚をコストを支払わずに登場できる。その後、自分の手札から、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚をこのデジモンか自分のテイマーの下に置くことで、≪2ドロー≫。",
                "【攻擊結束時】【消滅時】從我方手牌/廢卡區中，1張持有進化元效果黃色/黑色/紫色的馴獸師卡不需耗費消耗值即可登場。之後，從我方手牌中，將1張擁有「混合體」/「十鬥士」特徵的卡片放置在此數碼寶貝或我方馴獸師下面，《2抽》。",
                "【攻击结束时】【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的黄色/黑色/紫色驯兽师卡牌。此后，可从我方的手牌中，将1张拥有“混合体”/“十斗士”特征的卡牌置于此数码宝贝或我方驯兽师的下方，并《抽2张卡》。",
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
                run: |ctx| give_minus_4000(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| give_minus_4000(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_PLACE_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_PLACE_STAGES,
            },
        ),
        // Inherited [When Attacking]: the same −4000, granted to the stack carrying this card.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| give_minus_4000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOJI: CardDef = CardDef {
        number: "T-KJ",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    fn noop_run(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Nothing)
    }
    // A Tamer WITH inherited effects (both an inherited Effect and an inherited Persistent, so
    // either `has_inherited_effects` read accepts it) — the part-1 play target.
    static TAMER_INH: CardDef = CardDef {
        number: "T-TI",
        name: "Inheritamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| noop_run(ctx),
            },
        )],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_pctx| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &KOJI, &HYBRID, &TAMER_INH, &OPP, &OPP_BIG, &FILL,
        ])
    }

    // SDC: spirit digivolve onto a [Koji Minamoto] with ≥2 [Hybrid] under-cards for memory 3;
    // the [When Digivolving] gives an opponent Digimon −4000 DP for the turn.
    #[test]
    fn spirit_digivolve_from_koji_two_hybrids_cost_3_then_minus_4000() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HY", "T-HY", "T-KJ"]));
        g.players[0].hand = vec!["AD1-015".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // 9000 DP → 5000 after −4000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![20])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("AD1-015"),
            "Beowolfmon spirit-evolved onto the [Koji Minamoto] (≥2 [Hybrid] under)"
        );
        assert_eq!(c.memory, 5, "fixed spirit cost 3 paid (8 → 5)");
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            5000,
            "[When Digivolving]: the opponent Digimon got −4000 DP for the turn"
        );
    }

    // [On Deletion] (after losing a battle): play the Tamer from the trash free, then place the
    // hand [Hybrid] under a pre-existing Tamer as the cost → ＜Draw 2＞.
    #[test]
    fn on_deletion_plays_tamer_then_places_hybrid_under_tamer_draws_2() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-015"])); // entered_turn 0 → may attack
        g.players[0].battle.push(inst(2, &["T-TI"])); // a pre-existing Tamer destination
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TI".into()];
        g.players[1].battle.push({
            // 14000 DP: the printed [When Attacking] −4000 leaves 10000 > 8000, so the
            // attacker still LOSES the battle and its [On Deletion] fires.
            let mut i = inst(20, &["T-BIG"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                // the −4000 target / the place destination — take the first legal option
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )), // both yes/no gates: opt in
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Beowolfmon lost the battle (8000 vs 10000) and was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|c| c == "AD1-015"),
            "the deleted Beowolfmon is in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("T-TI")),
            "the Tamer with inherited effects was played from the trash for free"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-HY".to_string(), "T-TI".to_string()],
            "the hand [Hybrid] was placed under the pre-existing Tamer (bottom, §4-4-2)"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string(), "T-FILL".to_string()],
            "＜Draw 2＞ resolved after the place cost was paid"
        );
        assert_eq!(c.players[0].deck.len(), 1, "exactly 2 cards drawn");
    }

    // box2 [End of Attack]: unlike the [On Deletion] test above, Beowolfmon attacks the PLAYER
    // (no opponent Digimon to lose a battle to) and SURVIVES, so this box — not [On Deletion] —
    // fires the shared handler.
    #[test]
    fn end_of_attack_plays_tamer_then_places_hybrid_under_self_draws_2() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-015"])); // entered_turn 0 → may attack
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TI".into()];
        // No p1 battle Digimon (box1's −4000 pick auto-skips): Beowolfmon definitely survives
        // the attack, reaching [End of Attack] instead of [On Deletion]. A weak security card
        // keeps the attack a normal single check (not an instant game-over on empty security).
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Beowolfmon survived the attack"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-TI")),
            "the Tamer with inherited effects was played from the trash for free"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-HY".to_string(), "AD1-015".to_string()],
            "the hand [Hybrid] was placed under self (bottom, §4-4-2)"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string(), "T-FILL".to_string()],
            "＜Draw 2＞ resolved after the place cost was paid"
        );
    }

    // Inherited [When Attacking] (box #4): the same −4000, granted from Beowolfmon's
    // digivolution-card position when the STACK carrying it attacks.
    #[test]
    fn inherited_when_attacking_gives_minus_4000() {
        static TOP: CardDef = CardDef {
            number: "T-TOP15",
            name: "T-TOP15",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-015", "T-TOP15"])); // buried under the top
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            5000,
            "the inherited −4000 landed on the opponent (9000 → 5000)"
        );
    }

    // Q6911: digivolving from a Koji played THIS turn does NOT allow attacking this turn
    // (no ＜Rush＞) — while another Digimon of the same player still can.
    #[test]
    fn q6911_cannot_attack_after_spirit_digivolving_from_tamer_played_this_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        let mut koji = inst(1, &["T-HY", "T-HY", "T-KJ"]);
        koji.played_this_turn = true;
        koji.entered_turn = 9; // played THIS turn
        g.players[0].battle.push(koji);
        g.players[0].battle.push(inst(5, &["T-FILL"])); // entered_turn 0 — the positive control
        g.players[0].hand = vec!["AD1-015".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push({
            let mut i = inst(20, &["T-OPP"]); // 9000 → 5000 after the [When Digivolving] −4000
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![20])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("AD1-015"),
            "the spirit digivolve itself succeeded"
        );
        let legal = crate::legal_actions(c, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "no ＜Rush＞: it can't attack the turn its Tamer source was played (Q6911)"
        );
        assert!(
            legal
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 5, .. })),
            "positive control: an older Digimon of the same player CAN attack"
        );
    }
    #[test]
    fn on_deletion_can_place_under_the_tamer_it_just_played() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-015"]));
        g.players[0].hand = vec!["T-HY".into(), "T-TI".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut foe = inst(20, &["T-BIG"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut saw_place = false;
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = e.decision().unwrap().clone();
            if decision
                .prompt
                .processing_label
                .as_ref()
                .or(decision.prompt.label.as_ref())
                .is_some_and(|label| label.en == PLACE_GATE.en)
            {
                saw_place = true;
                assert_eq!(e.game().players[0].battle.len(), 1);
                assert_eq!(
                    e.game().players[0].battle[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some("T-TI")
                );
                assert_eq!(e.game().players[0].hand, vec!["T-HY".to_owned()]);
            }
            step = match decision.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(
            saw_place,
            "the newly played Tamer is a real placement destination"
        );
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-HY".to_owned(), "T-TI".to_owned()]
        );
        assert_eq!(e.committed().players[0].hand, vec!["T-FILL".to_owned(); 2]);
    }
}
