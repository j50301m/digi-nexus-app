//! EX6-027 Ophanimon ACE（オファニモンACE） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Throne]·[Three Great Angels].
//! Digivolve (standard): Yellow/Red Lv.5: Cost 4 (§4-24 "/" = OR → two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Angewomon]: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of
//!     your opponent's Digimon gets -8000 DP until the end of their turn.
//!   [All Turns] [Once Per Turn] When a card is removed from your security stack, if it's your turn,
//!     this Digimon may gain ＜Security A. +1＞ for the turn and attack. If it's your opponent's turn,
//!     ＜Recovery +1 ≪Deck≫＞.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3705, Q3744, Q3745, Q3746.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_027::DEBUFF_PROMPT;
use crate::decision::prompt::catalog::ex6_027::SEC_MODE_PROMPT;
use crate::decision::prompt::catalog::ex6_027::TRASH_SECURITY_GATE;
// Mode labels: index 0 = top card, 1 = bottom card (order preserved — index 1 maps to
// Op::TrashThisSecurityCardAt{index:0} in the handler below).
use crate::decision::prompt::catalog::ex6_027::GAIN_ATTACK_GATE;
use crate::decision::prompt::catalog::ex6_027::MODE_TRASH_BOTTOM;
use crate::decision::prompt::catalog::ex6_027::MODE_TRASH_TOP;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX6-027");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_SECURITY_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &SEC_MODE_PROMPT,
        top_label: &MODE_TRASH_TOP,
        bottom_label: &MODE_TRASH_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "1 of your opponent's Digimon gets -8000 DP until the end of their turn." (mandatory if a
        // target).
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -8000,
            duration: until_their_turn_end(ctx),
        }]))
    }),
});

/// `[All Turns][Once Per Turn]` `When::WhenSecurityRemoved` — reacts only to OUR OWN security.
fn on_security_removed(ctx: &ActivationCtx) -> RunResult {
    // Scope: only when the removal was from THIS controller's security stack.
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == ctx.controller {
        // Q3745/Q3705: sickness and suspension still exclude attackers; effect attacks ignore ordinary memory gates.
        if !ctx.can_effect_attack(&me, OptionalAttackScope::Any) {
            return Ok(Outcome::Nothing);
        }
        if !ctx.activation_gate(&GAIN_ATTACK_GATE)? {
            return Ok(Outcome::Nothing);
        }
        // Q3746 BUNDLE: gain SecA+1 AND a MANDATORY attack (never optional — legality pre-checked).
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            },
            Op::ForceAttack {
                attacker: me,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            },
        ]))
    } else {
        // "If it's your opponent's turn, ＜Recovery +1 ≪Deck≫＞."
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX6-027",
    name: "オファニモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Standard "Yellow/Red Lv.5: Cost 4" — §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Angewomon]: Cost 3 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("エンジェウーモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::THRONE,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    also_named: &["オファニモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of your opponent's Digimon gets -8000 DP until the end of their turn.",
                "【登場時】【進化時】自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-8000。",
                "【登場時】【進化時】從我方安全區上面或下面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【登场时】【进化时】可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, if it's your turn, this Digimon may gain ＜Security A. +1＞ for the turn and attack. If it's your opponent's turn, ＜Recovery +1 ≪Deck≫＞.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、自分のターンなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得て、このデジモンでアタックできる。相手のターンなら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若是我方回合，在回合結束前，此數碼寶貝獲得《S攻擊+1》，可使用此數碼寶貝進行攻擊。若是對方回合，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若在我方的回合，则直到回合结束为止，此数码宝贝可以获得《安防攻击+1》效果，并用此数码宝贝进行攻击。若在对方的回合，则《恢复+1〈卡组〉》。",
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
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEWOMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 Digimon whose [Main] trashes the TOP of p0's OWN security (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // A trait-less Lv.5 body of the first printed digivolve colour — the blast source (and it
    // matches only ONE printed line, so the blast asks no line question of its own).
    static T_SRC5: CardDef = CardDef {
        number: "T-SRC5B",
        name: "Src5bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static T_ATK: CardDef = CardDef {
        number: "T-ATKB",
        name: "Attackbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static T_JUNK: CardDef = CardDef {
        number: "T-JUNKB",
        name: "Junkbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack this ACE digivolves
    // out of hand onto the Lv.5 source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &T_SRC5, &T_ATK, &T_JUNK]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.players[0].battle.push(inst(1, &["T-SRC5B"]));
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        g.players[1].battle.push(inst(20, &["T-ATKB"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),  // take the blast in the counter window
                Answer::Bool(true),     // §15-7-4: accept the security-trash cost
                Answer::Iids(vec![20]), // the resulting [When Digivolving] -8000 DP target
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX6-027"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [On Play] (effect index 1): a from-hand play pays the security-trash cost and gives one
    // opponent Digimon -8000 DP.
    #[test]
    fn on_play_trashes_security_and_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &T_ATK, &T_JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        g.players[1].battle.push(inst(20, &["T-ATKB"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),     // §15-7-4: accept the security-trash cost
                Answer::Iids(vec![20]), // the -8000 DP target
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            0,
            "8000 - 8000 = 0 for the chosen opponent Digimon"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card was trashed as the cost"
        );
        assert_eq!(c.memory, 8 - 7, "the printed play cost was paid");
    }

    #[test]
    fn ace_alias_blast_overflow_and_special_digivolve() {
        assert!(
            CARD.properties.contains(&Property::Overflow(4)),
            "＜Overflow (-4)＞"
        );
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(crate::test_name_is(&CARD, "オファニモン"), "ACE alias");
        assert!(crate::test_name_is(&CARD, "オファニモンACE"));
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "Yellow OR Red Lv.5 + [Angewomon] special line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("エンジェウーモン") && r.cost == 3),
            "[Digivolve] [Angewomon]: Cost 3 (exact name)"
        );
    }

    // [On Play] via digivolve from Angewomon: trash 1 security (cost) → -8000 DP on an opponent.
    #[test]
    fn on_play_trashes_security_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &OPP, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"])); // Angewomon → digivolve into Ophanimon:3
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // §8-1-3 draw
        g.players[0].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 10000 DP
        let my_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // Two ChooseMode gates in order: (1) the digivolve COST line (cost 3 [Angewomon] vs
                // cost 4 colour) — either is fine; (2) the security-trash TOP/BOTTOM cost. Number(0)
                // works for both.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Accept the [On Play] cost gate; trashing our own security then fires Ophanimon's
                // OWN [All Turns] WhenSecurityRemoved gate (§15-4, our turn) — decline that one so
                // this test stays scoped to the [On Play] cost + debuff.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let accept = d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_SECURITY_GATE);
                    e.answer_choice(Answer::Bool(accept))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before - 1,
            "trashed 1 own security (the cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000 - 8000,
            "opponent -8000 DP"
        );
    }

    // §15-7-4: trashing your own security is the player's choice — declining the labeled gate keeps
    // the security card and gives no -8000.
    #[test]
    fn declining_the_cost_gate_keeps_the_security_card() {
        let reg = Registry::new(vec![&CARD, &T_ATK, &T_JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        g.players[1].battle.push(inst(20, &["T-ATKB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_SECURITY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the security-trash cost was offered as a gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "declined → the security card stays"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            8000,
            "declined → no -8000 DP"
        );
    }

    // Q3744: with 0 security cards, the [On Play] can't fire (no cost payable) — no -8000.
    #[test]
    fn on_play_noop_with_zero_security() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &OPP, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[0].security = vec![]; // 0 security
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            10000,
            "Q3744: no security ⇒ no effect ⇒ no -8000"
        );
    }

    // [All Turns] on the OPPONENT's turn: a card is removed from p0's security (p1 attacks the player
    // → the §13 security check removes a card) → Ophanimon's opp-turn branch ＜Recovery +1 (Deck)＞.
    #[test]
    fn opponent_turn_recovers_on_security_removed() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.turn = 1; // p1's turn → p0 (Ophanimon owner) is the NON-turn player
        g.phase = Phase::Main;
        g.memory = -8; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle.push(inst(1, &["EX6-027"])); // the reactor
        g.players[0].security = vec![SecCard::down("T-JUNK".into())]; // the card the check will remove
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // ＜Recovery＞ fuel
        g.players[1].battle.push(inst(20, &["T-JUNK"])); // p1 attacker (unsuspended → can attack player)
        g.players[1].deck = vec!["T-JUNK".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The §13 check removed p0's security card → the WhenSecurityRemoved reactor fired on p1's
        // turn → ＜Recovery +1 (Deck)＞ moved 1 card from p0's deck onto p0's security.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "＜Recovery +1 (Deck)＞ moved 1 deck card to security on the opponent-turn removal"
        );
    }

    // The opponent-turn branch, driven so the attack is provably legal (memory on the CURRENT turn
    // holder's side, §16-16) and the whole chain really runs: the §13 check trashes p0's security
    // card (p0's trash grows), the reactor's ＜Recovery +1 ≪Deck≫＞ moves 1 deck card back onto
    // security (deck −1, security back to 1).
    #[test]
    fn opponent_turn_recovery_fires_on_a_real_security_check() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.turn = 1; // p1's turn → p0 (Ophanimon owner) is the NON-turn player
        g.phase = Phase::Main;
        g.memory = -8; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle.push(inst(1, &["EX6-027"])); // the reactor
        g.players[0].security = vec![SecCard::down("T-JUNK".into())]; // the card the check will remove
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // ＜Recovery＞ fuel
        g.players[1].battle.push(inst(20, &["T-JUNK"])); // p1 attacker (unsuspended → can attack player)
        g.players[1].deck = vec!["T-JUNK".into()];
        let deck_before = g.players[0].deck.len();
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            trash_before + 1,
            "the §13 check really removed p0's security card (it went to the trash)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "＜Recovery +1 (Deck)＞ moved 1 deck card on the opponent-turn removal"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "security is back to 1 (checked away, then recovered from the deck)"
        );
    }

    // Q3746 + Q3745: on YOUR turn a security removal → may gain SecA+1 AND attack, bundled. A
    // summoning-sick / suspended Ophanimon (can't attack) gets NEITHER.
    #[test]
    fn your_turn_bundle_gated_on_can_attack() {
        let reg = Registry::new(vec![&CARD, &SEC_TRASHER, &OPP, &JUNK]);
        // Case A: Ophanimon can attack → the bundle is offered; accept → SecA+1 granted AND it attacks.
        let mut g = base();
        g.players[0].battle.push({
            let mut i = inst(1, &["EX6-027"]); // reactor, NOT summoning-sick
            i.entered_turn = 1;
            i
        });
        g.players[0].battle.push(inst(2, &["T-STR"])); // trashes p0's own top security
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g.players[1].security = vec![SecCard::down("T-JUNK".into())]; // so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // accept the bundle
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            saw_gate,
            "the your-turn 'may gain and attack' gate was offered"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Q3746: accepting granted ＜Security A. +1＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Q3746: accepting also attacked (Ophanimon suspended on the forced attack declaration)"
        );

        // Case B: a SUMMONING-SICK Ophanimon (played this turn) can't attack → NO gate, no SecA.
        let mut g2 = base();
        g2.players[0].battle.push({
            let mut i = inst(1, &["EX6-027"]);
            i.played_this_turn = true; // summoning-sick (Q3745)
            i
        });
        g2.players[0].battle.push(inst(2, &["T-STR"]));
        g2.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g2.players[1].security = vec![SecCard::down("T-JUNK".into())];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::ActivateMain { iid: 2 });
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 20 {
            guard2 += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e2.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c2 = e2.committed();
        assert!(
            !crate::has_keyword(c2, &reg, 1, Property::SecurityAttack(1)),
            "Q3745: a summoning-sick Ophanimon can't gain (can't attack) — no bundle"
        );
    }

    #[test]
    fn your_turn_bundle_after_paid_digivolve_crosses_memory_zero() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &JUNK]);
        let mut g = base();
        g.memory = 2; // legal Angewomon special digivolve cost 3 crosses memory 0
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].hand = vec!["EX6-027".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g.players[1].security = vec![SecCard::down("T-JUNK".into()); 3];
        g.players[1].deck = vec!["T-JUNK".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_bundle = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GAIN_ATTACK_GATE)
            {
                saw_bundle = true;
                assert_eq!(
                    e.game().memory,
                    -1,
                    "the paid digivolve crossed memory 0 at the bundle gate"
                );
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&GAIN_ATTACK_GATE)
                    {
                        saw_bundle = true;
                        assert_eq!(
                            e.game().memory,
                            -1,
                            "the paid digivolve crossed memory 0 at the bundle gate"
                        );
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_bundle,
            "effect attack remains available after paid digivolve crosses zero"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended)
        );
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "Security Attack +1 checked two cards"
        );
    }
}
