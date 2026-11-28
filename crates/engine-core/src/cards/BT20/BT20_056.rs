//! BT20-056 Alphamon（アルファモン） — Digimon / Black·Yellow / Lv.6 / DP 11000 / play 12 / Mega / Vaccine /
//!   [Holy Warrior]·[X Antibody]·[Royal Knight]·[Chronicle].
//! Digivolve: Black·Yellow Lv.5: Cost 3 (an OR — a black OR a yellow Lv.5 source, §4-24).
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] ＜Recovery +1 ≪Deck≫＞. Then, if during an attack, 1 of your Digimon
//!     in the breeding area may digivolve into a level 6 or lower [Chronicle] trait Digimon card in the
//!     hand or trash without paying the cost.
//!   [All Turns] [Once per Turn] When security stacks are removed from, 1 of your opponent's Digimon
//!     gets -8000 DP for the turn.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, if this Digimon is [Alphamon: Ouryuken], by trashing your top security card, it
//!     doesn't leave.
//! [Security] (none)
//! Q&A: Q4389 — the breeding-area digivolve done by the [On Play]/[When Digivolving] does NOT trigger
//!   the digivolving breeding Digimon's own [When Digivolving]. Q4724 — if an opponent's Digimon is
//!   attacking and another effect digivolves one of your Digimon into this card, that DOES meet the
//!   "if during an attack" condition. Q4390 — [Security] effects take precedence on a simultaneous check.

use crate::card_query::catalog::bt20_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_056::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt20_056::PREVENT_GATE;

use crate::decision::prompt::catalog::bt20_056::BREED_DIGIV_PICK;

/// The breeding-digivolve candidate: a ≤Lv.6 Digimon card with the [Chronicle] trait.
fn chronicle_le6_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && crate::card_query::catalog::bt20_056::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: ＜Recovery +1 (Deck)＞, then (if during an attack) the breeding
/// Digimon may digivolve into a ≤Lv.6 [Chronicle] from hand/trash free (M7 widening; BT20-018 sibling).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // ＜Recovery +1 (Deck)＞ — always (the §16-6 top-of-deck-to-security).
    let ops = vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }];
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        digivolve_breeding_during_attack(ctx)
    }))
}

fn digivolve_breeding_during_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.current_attack().is_some() {
        breeding_digivolve_free_step(
            ctx,
            &mut ops,
            &[Zone::Hand, Zone::Trash],
            chronicle_le6_digimon,
            &BREED_DIGIV_PICK,
            &crate::effect_evolution::catalog::bt20_056::RESPECT,
        )?;
    }
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns][Once per Turn]` `When::WhenSecurityRemoved`: 1 opponent Digimon gets -8000 DP for the turn.
fn on_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -8000,
        duration: Duration::ThisTurn,
    }]))
}

/// Inherited `[All Turns][Once Per Turn]` self-leave prevent (BT18-030 template): when the carrier
/// would leave OTHER than by the controller's own effect, IF it is [Alphamon: Ouryuken], by trashing
/// the controller's top security card it doesn't leave.
static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // "this Digimon would leave"
        }
        // "other than by your effects" — exclude ONLY the controller's own effect (a battle/rule leave with
        // `by_player == None` is NOT excluded — the prevent covers it).
        if by_player == Some(ctx.controller) {
            return false;
        }
        // "if this Digimon is [Alphamon: Ouryuken]" — gate on the carrier's top name (alias-aware).
        if !top_card_def(ctx.game, ctx.registry, me)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        {
            return false;
        }
        // §15-7 cost = trash the controller's top security card: unpayable with empty security.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT20-056",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24), NOT a single Black+Yellow AND source.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CHRONICLE,
    ],
    properties: &[Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜Recovery +1(Deck)＞. Then, if during an attack, 1 of your Digimon in the breeding area may digivolve into a level 6 or lower [Chronicle] trait Digimon card in the hand or trash without paying the cost.",
                "【登場時】【進化時】≪リカバリー+1《デッキ》≫。その後、アタック中なら、育成エリアの自分のデジモン1体を手札/トラッシュの特徴に「クロニクル」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】《復活+1《卡組》》。之後，若在攻擊中，我方1隻育成區的數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中擁有「編年史」特徵Lv.6以下的數碼寶貝卡。",
                "【登场时】【进化时】《恢复+1〈卡组〉》。此后，若在攻击中，则可以不支付费用将我方养成区中的1只数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once per Turn] When security stacks are removed from, 1 of your opponent's Digimon gets -8000 DP for the turn.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-8000。",
                "【雙方回合】［每回合1次］安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, if this Digimon is [Alphamon: Ouryuken], by trashing your top security card, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンが「アルファモン：王竜剣」なら、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，若此數碼寶貝是「阿爾法獸：王龍劍」，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，若此数码宝贝为“阿尔法兽：王龙剑”，则可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p0 Option whose [Main] trashes the TOP of p0's OWN security (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
    // The carrier name [Alphamon: Ouryuken] (so the inherited prevent is live above this card).
    static OURYUKEN: CardDef = CardDef {
        number: "T-OUR",
        name: "アルファモン：王竜剣",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes the controller's iid 1 by effect (an opp-effect leave).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn barrier_dual_lines_and_xantibody() {
        assert!(
            CARD.properties.contains(&Property::Barrier),
            "printed ＜Barrier＞"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody HYPHEN canonical"
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play]): ＜Recovery +1＞ adds 1 to the security
    // stack, via a real digivolve.
    #[test]
    fn when_digivolving_recovers_one() {
        let reg = Registry::new(vec![&CARD, &SRC5, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-056".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // §8-1-3 draw + ＜Recovery＞ fuel
        let sec_before = g.players[0].security.len();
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
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
    }

    // box1 [On Play] (same body as box2): ＜Recovery +1＞ adds 1 to the security stack, via a real
    // play.
    #[test]
    fn on_play_recovers_one() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-056".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // ＜Recovery＞ fuel
        let sec_before = g.players[0].security.len();
        g.players[1].deck = vec!["T-JUNK".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
    }

    // [All Turns][OPT]: a security removal → 1 opponent Digimon gets -8000 DP for the turn.
    #[test]
    fn security_removed_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_TRASHER, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-056"])); // the reactor
        g.players[0].battle.push(inst(2, &["T-STR"])); // trashes p0's own top security
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 9000 → -8000 = 1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "opponent got -8000 DP (9000 → 1000)"
        );
    }

    // Inherited [All Turns]: an opponent effect deletes the [Alphamon: Ouryuken] carrier → trash top
    // security → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave_when_ouryuken() {
        let reg = Registry::new(vec![&CARD, &OURYUKEN, &OPP_DELETE, &JUNK]);
        let mut g = base();
        g.turn = 1;
        g.memory = -10; // opponent (p1) acts on their turn
        g.players[0].battle.push(inst(1, &["BT20-056", "T-OUR"])); // Alphamon: Ouryuken on top of Alphamon
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash top security to prevent the leave
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
    }

    // Inherited prevent only fires for [Alphamon: Ouryuken] — a non-matching carrier leaves normally.
    #[test]
    fn inherited_does_not_fire_for_non_ouryuken() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_DELETE, &JUNK]);
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["BT20-056", "T-SRC5"])); // a non-Ouryuken carrier
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "non-Ouryuken carrier left (no prevent)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "security untouched (the gate's name check failed)"
        );
    }
    #[test]
    fn first_step_finishes_before_optional_breeding_digivolution() {
        static BREED3: CardDef = CardDef {
            number: "T-BR3",
            name: "Breeding3",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        static CHRONICLE4: CardDef = CardDef {
            number: "T-CH4",
            name: "Chronicle4",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            traits: &[crate::TypeTrait::CHRONICLE],
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &BREED3, &CHRONICLE4]);
        for has_first_step in [false, true] {
            for (from_trash, accept) in [(false, false), (false, true), (true, false), (true, true)]
            {
                let mut g = base();
                g.players[0].battle.push(inst(1, &["T-SRC5"]));
                g.players[0].breeding.push(inst(9, &["T-BR3"]));
                g.players[0].hand = vec!["BT20-056".into()];
                if from_trash {
                    g.players[0].trash = vec!["T-SRC5".into(), "T-CH4".into()];
                } else {
                    g.players[0].hand.push("T-CH4".into());
                }
                g.players[0].deck = vec!["T-SRC5".into(); 1 + usize::from(has_first_step)];

                // Synthetic open attack window isolates this continuation from the attack driver.
                g.current_attack = Some(crate::AttackState::declared(
                    1,
                    99,
                    crate::AttackTargetData::Player,
                ));
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                });
                let mut saw_gate = false;
                for _ in 0..30 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    r = match e.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. } => {
                            e.answer_choice(Answer::Iids(vec![10]))
                        }
                        DecisionKind::ChooseNumber { max, .. } => {
                            e.answer_choice(Answer::Number(max))
                        }
                        DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        DecisionKind::ChooseCards {
                            options,
                            zones,
                            min: 0,
                            ..
                        } => {
                            saw_gate = true;
                            assert_eq!(
                                e.game().players[0].security.len(),
                                usize::from(has_first_step)
                            );
                            assert_eq!(
                                e.game().players[0].breeding[0].stack(),
                                vec!["T-BR3".to_string()]
                            );

                            assert_eq!(options, ["T-CH4"]);
                            assert!(
                                zones.is_empty(),
                                "single-source candidates need no disambiguation tag"
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .hand
                                    .iter()
                                    .any(|card| card.number() == "T-CH4"),
                                !from_trash
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .trash
                                    .iter()
                                    .any(|card| card.number() == "T-CH4"),
                                from_trash
                            );
                            e = Engine::restore(e.snapshot(), &reg);
                            e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                        }
                        other => panic!("unexpected decision {other:?}"),
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert!(saw_gate);
                assert_eq!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == "T-CH4"),
                    !from_trash && !accept
                );
                assert_eq!(
                    e.committed().players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == "T-CH4"),
                    from_trash && !accept
                );
                assert_eq!(
                    e.committed().players[0].breeding[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(if accept { "T-CH4" } else { "T-BR3" })
                );
            }
        }
    }
}
