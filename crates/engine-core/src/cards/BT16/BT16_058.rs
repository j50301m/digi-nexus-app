//! BT16-058 Dorugamon（ドルガモン） — Digimon / Black,Purple / Lv.4 / DP 5000 / play 5 / Champion / Data
//! Traits: Beast Dragon · X-Antibody · SoC
//! Digivolve: Black,Purple Lv.3: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [Dorumon] or Lv.3 w/[SoC] trait: Cost 2.
//! [Effect]
//!   ＜Collision＞ (During this Digimon's attack, all of your opponent's Digimon gain ＜Blocker＞,
//!     and the opponent blocks if able.)
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, ＜Draw 1＞. Then, if a Tamer card
//!     with the [SoC] trait is in this Digimon's digivolution cards, until the end of your opponent's
//!     turn, 1 of their Digimon gains "[Start of Your Main Phase] This Digimon attacks."
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! (no official Q&A)
//!
//! Q&A references: Q2558.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_058::COST_GATE;
use crate::decision::prompt::catalog::bt16_058::COST_TRASH;
use crate::decision::prompt::catalog::bt16_058::GRANT_TARGET;

/// Whether THIS Digimon's digivolution cards contain a Tamer card with the [SoC] trait.
fn soc_tamer_in_stack(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt16_058::TRAIT_EXACT_1.matches(&d)
    })
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        let hand = ctx.game.own_hand().to_vec();
        if hand.is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                move |ctx, _| {
                    let mut ops = Vec::new();
                    // "Then, if a Tamer card with the [SoC] trait is in this Digimon's digivolution cards,
                    // …grant a forced-attack box to 1 opponent Digimon until the end of your opponent's turn."
                    if soc_tamer_in_stack(ctx, me)
                        && let Some(t) = ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &GRANT_TARGET,
                        )?
                    {
                        ops.push(Op::GrantEffect {
                            targets: vec![t],
                            source: "BT16-058".to_string(),
                            effect_idx: 1, // the granted "This Digimon attacks" body below
                            expires: until_their_turn_end(ctx),
                        });
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

/// GRANTED body (`ActiveAt::Granted`, `When::StartOf(Main)`): the host Digimon attacks at the start
/// of its controller's main phase (ST15-16 A5 forced-attack idiom).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT16-058",
    name: "ドルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dorumon]: Cost 2 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ドルモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[SoC] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["SoC"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, ＜Draw 1＞. Then, if a Tamer card with the [SoC] trait is in this Digimon's digivolution cards, until the end of your opponent's turn, 1 of their Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【登場時】【進化時】自分の手札を1枚破棄することで、≪1ドロー≫。その後、このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】廢除我方手牌1張，並《1抽》。之後，若此數碼寶貝的進化元中有擁有「SoC」特徵的馴獸師卡，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并《抽1张卡》。此后，若此数码宝贝的进化源中存在拥有“SoC”特征的驯兽师卡牌，则直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        // effect_idx 1 = the GRANTED forced-attack body (ActiveAt::Granted keeps it out of the
        // printed sweeps; fires only once installed onto an opponent Digimon).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_TAMER: CardDef = CardDef {
        number: "T-SOC",
        name: "SoCTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "ドルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_collision_and_inherited_dp() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.next_iid = 20;
        // (1) Dorugamon on TOP → its printed ＜Collision＞ icon is a top-box ability (§4-3-3), so it
        // grants the keyword. No under-card → its own printed 5000 DP, no inherited bonus.
        g.players[0].battle.push(inst(1, &["BT16-058"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞ on top"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "printed DP, no inherited bonus on the top"
        );
        // (2) Dorugamon BURIED under a 4000 top → only its INHERITED +1000 box is live (§4-3-3 — a
        // buried card's printed icon does NOT grant ＜Collision＞, only its inherited box applies).
        g.players[0].battle.push(inst(2, &["BT16-058", "T-OPP"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Collision),
            "buried ＜Collision＞ does NOT grant (§4-3-3)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "inherited +1000 (4000 top + 1000)"
        );
    }

    // [When Digivolving]: digivolve onto a Dorumon that already has an [SoC] Tamer under it → trash 1
    // → draw 1 → grant an opponent Digimon the forced-attack box (the [SoC] Tamer is now under
    // Dorugamon's stack).
    #[test]
    fn digivolve_trash_draw_and_grant_forced_attack() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SRC3, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // The source Dorumon (Lv.3, black) with an [SoC] Tamer under it (bottom = the Tamer).
        g.players[0].battle.push(inst(1, &["T-SOC", "T-SRC3"]));
        // Hand: Dorugamon (digivolve source) + a filler to trash for the cost.
        g.players[0].hand = vec!["BT16-058".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the optional trash cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash filler
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert_eq!(e.game().players[0].deck.len(), before_deck - 2);
                    assert_eq!(e.game().players[0].trash, vec!["T-FILL".to_string()]);
                    e.answer_choice(Answer::Iids(vec![10])) // grant target
                }
                // SRC3 (Black Lv.3, named "Dorumon") now satisfies both the split Black
                // colour line (cost 3) and the named [Dorumon] line (cost 2) — pick either
                // (index 0); this test checks draw count, not the exact cost paid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Digivolve drew 1 (§8-1-3) + the box drew 1 = deck −2 net (hand: pitched 1, drew 2).
        assert_eq!(
            c.players[0].deck.len(),
            before_deck - 2,
            "§8-1-3 draw + ＜Draw 1＞ both fired"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            opp.installed().iter().any(|ins| ins.source == "BT16-058"),
            "the forced-attack box was granted to the opponent Digimon"
        );
    }

    // Without an [SoC] Tamer in the digivolution cards, the "then" grant is skipped (still draws).
    #[test]
    fn digivolve_no_soc_tamer_skips_grant() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // A plain Dorumon source (no Tamer under it).
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT16-058".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // SRC3 (Black Lv.3, named "Dorumon") now satisfies both the split Black
                // colour line (cost 3) and the named [Dorumon] line (cost 2) — pick either
                // (index 0); this test checks draw count, not the exact cost paid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            before_deck - 2,
            "§8-1-3 draw + ＜Draw 1＞ both fired"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert!(
            !opp.installed().iter().any(|ins| ins.source == "BT16-058"),
            "no grant without an [SoC] Tamer in the digivolution cards"
        );
    }

    // box0 [On Play]: playing Dorugamon from hand also offers the trash-1-draw-1 cost.
    #[test]
    fn on_play_trash_and_draw() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-058".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), before_deck - 1, "＜Draw 1＞ fired");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the hand card was trashed as cost"
        );
    }

    // box1 [Start of Main] (the GRANTED forced-attack body): once installed on an opponent Digimon,
    // it force-attacks at the start of that controller's Main phase.
    #[test]
    fn granted_body_forces_attack_at_start_of_main() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // the recipient's (p1's) own turn
        g.phase = Phase::Breeding; // AdvancePhase Breeding → Main fires Main's start hooks
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        let mut recipient = inst(10, &["T-OPP"]);
        recipient.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT16-058".into(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
            granter: Some(0),
            granted_source: None,
        });
        g.players[1].battle.push(recipient);
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // survive the forced attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_none_or(|i| i.suspended),
            "the granted Digimon force-attacked (suspended on declare, or was removed by battle)"
        );
    }
    #[test]
    fn collision_forces_an_opponent_without_printed_blocker_to_block() {
        crate::persistent_test_support::assert_collision_grants_blocker(&CARD);
    }
}
