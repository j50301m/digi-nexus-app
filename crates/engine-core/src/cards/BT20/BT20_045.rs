//! BT20-045 Examon ACE（エグザモンACE） — Digimon / Green·Red·Blue / Lv.7 / DP 15000 / play cost 9 / Mega / Data /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve: Green/Red/Blue Lv.6: Cost 5.
//! [Special Digivolution Condition] [DNA Digivolve] Green Lv.6 + blue Lv.6: Cost 0.
//! [Effect]
//!   {Hand} [Counter] ＜Blast DNA Digivolve ([Breakdramon] + [Slayerdramon])＞ (1 of your specified
//!     Digimon and 1 specified card in the hand may DNA digivolve into this card.)
//!   ＜Raid＞ ＜Piercing＞ ＜Blocker＞ ＜Evade＞
//!   [When Digivolving] If DNA digivolving, return all of your opponent's Digimon with the highest DP
//!     to the bottom of the deck.
//!   [All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend.
//! [Special Rule] ＜Overflow (-5)＞
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4368, §2-3-1-4, §4-19, §4-24, §8-2-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_045::BLAST_DNA_GATE;
use crate::decision::prompt::catalog::bt20_045::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_045::UNSUSPEND_GATE;

/// Whether `def` is named [Breakdramon] or [Slayerdramon] for THIS card's DNA digivolution (printed
/// name OR a `dna_treat_as`-as_name scoped to Examon — so Wingdramon/Groundramon qualify, N7).
fn is_blast_source(ctx: &Ctx, source: DnaSource) -> bool {
    ctx.blast_dna_material_available(source, &CARD)
}

fn hand_counter_blast_dna(ctx: &ActivationCtx) -> RunResult {
    // Field source candidates: the controller's [Breakdramon]/[Slayerdramon] (incl. treat-as) Digimon.
    let field_cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_blast_source(ctx, DnaSource::Field(iid.clone())))
        .collect();
    // Hand source candidates: [Breakdramon]/[Slayerdramon] cards; battle effects do not apply here.
    let hand_cands: Vec<CardId> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
        .map(|(_, card)| card.clone())
        .collect();
    // Both source sets must be non-empty (the ACE itself is in hand — this is its {Hand} effect).
    if field_cands.is_empty() || hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast DNA Digivolve＞ is optional (a Counter the player may decline): gate, then pick each source.
    ctx.activate_selection(&BLAST_DNA_GATE, |ctx| {
        // ONE window: the ACE (a preselected sole-option target — this card in hand) + the field
        // source (left slot) + the hand source (right slot, a zone material).
        let Some(ace_pos) = ctx.activating_hand_idx() else {
            return Ok(Outcome::Nothing);
        };
        let hand_slot: Vec<DnaSourceCand> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
            .map(|(i, c)| DnaSourceCand::Zone {
                zone: CardZone::Hand,
                index: i,
                card: c.clone(),
            })
            .collect();
        let Some(choice) = ctx.pick_dna_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: vec![(ace_pos, CARD.number.to_string())],
            },
            DnaSourceSlots::Slots {
                slots: [
                    field_cands.into_iter().map(DnaSourceCand::Field).collect(),
                    hand_slot,
                ],
                headings: [
                    crate::cards::common::GROUP_BLAST_DNA_FIELD.clone(),
                    crate::cards::common::GROUP_BLAST_DNA_HAND.clone(),
                ],
            },
            Some(&|_, field, hand| ctx.blast_dna_set_available(ace_pos, field, hand)),
            &BLAST_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let [
            DnaPickedSource::Field(field_source),
            DnaPickedSource::Zone {
                zone: CardZone::Hand,
                index,
            },
        ] = choice.sources
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDnaDigivolve {
            hand_index: choice.target_idx,
            field_source,
            hand_source: index,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]`: if DNA digivolving, return ALL opponent Digimon at the highest effective DP
/// to the deck bottom.
fn when_digivolving_return_highest_dp(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing); // "If DNA digivolving"
    }
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let max_dp = CardNumber::highest(opp.iter().map(|iid| ctx.dp(iid)));
    if !max_dp.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    let ops = Simultaneous::ReturnToDeck {
        targets: opp
            .into_iter()
            .filter(|iid| ctx.game.dp(ctx.registry, iid) == max_dp)
            .collect(),
        top: false,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][OPT]` `When::WhenSuspended`: when ANY Digimon (either player's, Q4368) becomes
/// suspended, this Digimon may unsuspend.
fn on_any_suspend_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-045",
    name: "エグザモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(9),
    // The printed standard digivolve line "Green/Red/Blue Lv.6 cost 5" = §4-24 OR → three single-colour
    // lines (a one-line `&[Green, Red, Blue]` would wrongly demand a source of all three colours).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Green Lv.6 + blue Lv.6: Cost 0.
    blast_dna: Some(["ブレイクドラモン", "スレイヤードラモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    also_named: &["エグザモン"],
    properties: &[
        Property::Raid,
        Property::Piercing,
        Property::Blocker,
        Property::Evade,
        Property::Overflow(5),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon suspend, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]デジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Breakdramon] + [Slayerdramon])＞",
                "[手札]【カウンター】≪ブラストジョグレス《「ブレイクドラモン」+「スレイヤードラモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「破壞龍獸」+「斬龍獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“破坏龙兽”+“斩龙兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If DNA digivolving, return all of your opponent's Digimon with the highest DP to the bottom of the deck.",
                "【進化時】ジョグレス進化していたなら、最もDPの高い相手のデジモン全てをデッキの下に戻す。",
                "【進化時】若進行合體進化，將對方DP值最高的數碼寶貝全數放回卡組下面。",
                "【进化时】若进行了合步进化，则将对方所有DP最高的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_return_highest_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_suspend_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.6 [Breakdramon] (a DNA source by name + colour).
    static BREAKDRAMON: CardDef = CardDef {
        number: "T-BRK",
        name: "ブレイクドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A blue Lv.6 [Slayerdramon] (the other DNA source by name + colour).
    static SLAYERDRAMON: CardDef = CardDef {
        number: "T-SLY",
        name: "スレイヤードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_HI: CardDef = CardDef {
        number: "T-FHI",
        name: "FoeHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE_HI2: CardDef = CardDef {
        number: "T-FHI2",
        name: "FoeHigh2",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE_LO: CardDef = CardDef {
        number: "T-FLO",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Standard digivolve = three single-colour OR lines (no AND); icons + DNA + Overflow + alias.
    #[test]
    fn icons_dna_alias_and_or_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND digivolve line"
        );
        for c in [Color::Green, Color::Red, Color::Blue] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| r.colors == [c] && r.cost == 5)
            );
        }
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Evade));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert_eq!(CARD.dna.len(), 1);
        assert!(crate::test_name_is(&CARD, "エグザモン"));
        assert!(crate::test_name_is(&CARD, "エグザモンACE"));
    }

    // {Hand}[Counter] ＜Blast DNA Digivolve＞: fuse a field [Breakdramon] + a hand [Slayerdramon] into
    // Examon ACE; then (DNA path) return the highest-DP opponents to the deck bottom. REVERT-PROOF.
    #[test]
    fn blast_dna_fuses_then_returns_highest_dp() {
        let reg = Registry::new(vec![
            &CARD,
            &BREAKDRAMON,
            &SLAYERDRAMON,
            &FOE_HI,
            &FOE_HI2,
            &FOE_LO,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        // p0: a field Breakdramon (green Lv6) + the ACE & a Slayerdramon in hand.
        g.players[0].battle.push(inst(1, &["T-BRK"], false));
        g.players[0].hand = vec!["BT20-045".into(), "T-SLY".into()];
        g.players[0].deck = vec!["T-FLO".into(); 3]; // §8-2-3 DNA draw
        // p1: two 12000 (highest) + one 5000; one of them attacks the player (opens the counter window).
        g.players[1].battle.push(inst(10, &["T-FHI"], false));
        g.players[1].battle.push(inst(11, &["T-FHI2"], false));
        g.players[1].battle.push(inst(12, &["T-FLO"], false));
        g.players[1].battle.push(inst(13, &["T-FHI"], false)); // the attacker (12000)
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 13,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The one Blast window: the ACE target + the field Breakdramon + the hand
                // Slayerdramon.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    dna_grouped_answer(&options, &groups, "BT20-045", &["T-BRK", "T-SLY"]),
                ),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // The ACE fused (a battle instance whose top is Examon ACE).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-045")),
            "blast-DNA fused into Examon ACE"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT20-045"),
            "ACE left hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-SLY"),
            "hand Slayerdramon left hand"
        );
        // Both 12000 opponents (the highest) returned (incl. the attacker iid 13); the 5000 survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "a 12000 returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other 12000 returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 5000 (not highest) stays"
        );
    }

    // [All Turns][OPT]: a suspended Examon ACE may unsuspend when ANY Digimon suspends (Q4368 — even
    // the opponent's). Drives a real opponent suspend via an effect.
    #[test]
    fn unsuspends_when_any_digimon_suspends() {
        // A Lv.3 [Main] suspender for the opponent — suspends one of THEIR own Digimon, firing the
        // broadcast `When::WhenSuspended` that Examon (already suspended) reacts to.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Examon ACE is SUSPENDED (iid 1).
        g.players[0].battle.push(inst(1, &["BT20-045"], true));
        // p1 (the turn player) has a suspender + a target.
        g.players[1].battle.push(inst(2, &["T-SUSP"], false));
        g.players[1].battle.push(inst(3, &["T-SUSP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // suspend p1's own iid 3
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // Examon may unsuspend → yes
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "Examon ACE unsuspended off an opponent's suspend (Q4368)"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.dp, CardNumber::new(12000));
        assert_eq!(crate::cards::card_st1_03::CARD.dp, CardNumber::new(2000));
        // The real attacker suspends, then deletes its real opponent in battle; the source is a bystander.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT20-045"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0]
                .battle
                .push(self_gate_instance(3, &["ST1-11"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for (index, (attacker, target)) in [(2, 9), (3, 10)].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Digimon(target),
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT20-045"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0, "both attacks are in the same turn");
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == target)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker && instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT20-045"));
                if index == 0 {
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 3 && !instance.suspended)
                    );
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && instance.suspended)
                    );
                }
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
