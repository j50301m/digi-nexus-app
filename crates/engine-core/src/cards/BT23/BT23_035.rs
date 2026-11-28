//! BT23-035 Dynasmon（デュナスモン） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Yellow/Red Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Witchelny]/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] By trashing your top security card, all of your opponent's
//!     Digimon get -6000 DP for the turn.
//!   [All Turns] [Once Per Turn] When your security stack is removed from, this Digimon gains
//!     ＜Security A. +1＞ until your turn ends. Then, if you have 3 or fewer security cards,
//!     ＜Recovery +1 ≪Deck≫＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5293, Q5294, Q5295, Q5296, §13-1-6, §15-16, §15-7, §16-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_035::COST_GATE;

/// `[On Play]/[When Digivolving]`: by trashing the own top security card, ALL opponent Digimon
/// get -6000 DP for the turn — an opponent-side timed AURA (Q5293: an opponent Digimon played
/// LATER this turn is also covered; at ≤6000 printed DP it rule-deletes on entry).
const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        let payable = ctx.game.security_len(p) > 0;

        if !payable {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                suspended: None,
                recipient: None,
                controller: p,
                dp: -6000,
                keyword: None,
                requires_keyword: None,
                attack_unsuspended_scope: None,
                restriction: None,
                max_digivolution_cards: None,
                min_level: None,
                max_level: None,
                required_trait: None,
                effect: None,
                side: AuraSide::Opponent,
                duration: Duration::ThisTurn,
                immunity: None,
            }]))
        }),
    }),
};

/// `[All Turns][OPT]`: when YOUR security stack is removed from, this Digimon gains ＜Sec A. +1＞
/// until your turn ends; then, if ≤3 security cards, ＜Recovery +1＞.
fn when_own_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "until your turn ends": on your own turn = this turn's end; on the opponent's turn it
    // survives through YOUR next turn (resolved at apply time).
    let dur = if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilEndOfYourNextTurn
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(1),
            duration: dur,
        }],
        move |ctx, _| {
            Ok(if ctx.game.security_len(ctx.controller) <= 3 {
                Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-035",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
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
        // [Special Digivolution Condition] Lv.5 w/[Witchelny]/[CS] trait: Cost 3 (OR = 2 lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ウィッチェルニー"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top security card, all of your opponent's Digimon get -6000 DP for the turn.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、ターン終了まで、相手のデジモン全てをDP-6000。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，在回合結束前，對方全數數碼寶貝的DP值-6000。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，直到回合结束为止，对方所有数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, this Digimon gains ＜Security A. +1＞ until your turn ends. Then, if you have 3 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、自分のターン終了まで、このデジモンは≪Sアタック+1≫を得る。その後、自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在我方回合結束前，此數碼寶貝獲得《S攻擊+1》。之後，若我方安全區卡片在3張以下，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到我方的回合结束为止，此数码宝贝获得《安防攻击+1》效果。此后，若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》。",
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
                run: |ctx| when_own_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP2: CardDef = CardDef {
        number: "T-OPP2",
        name: "Opp2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option that trashes the top security card of the user's OPPONENT (the removal driver).
    fn trash_opp_sec(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashSecurityTop { player: opp, n: 1 },
        ]))
    }
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-TRASHER",
        name: "SecTrasher",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_opp_sec(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Barrier));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ウィッチェルニー"] && r.level == Some(5) && r.cost == 3)
        );
    }

    // [On Play]: pay the security trash → ALL opponent Digimon -6000; the own-security removal
    // then fires the [All Turns] box (＜Sec A. +1＞ + ＜Recovery＞ at ≤3 remaining).
    #[test]
    fn on_play_mass_debuff_and_own_box_chains() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP2, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-035".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].battle.push(inst(21, &["T-OPP2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 3000, "9000 - 6000");
        assert_eq!(crate::effective_dp(c, &reg, 21), 1000, "7000 - 6000");
        // The cost trashed 1 (2 → 1); the own box then recovered 1 (1 ≤ 3, deck available).
        assert_eq!(
            c.players[0].security.len(),
            2,
            "trash 1, then ＜Recovery +1＞"
        );
        assert_eq!(c.players[0].deck.len(), 1);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT23-035"))
            .expect("Dynasmon on field");
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::SecurityAttack(1)),
            "the own-security removal granted ＜Sec A. +1＞"
        );
    }

    // [When Digivolving]: the identical mass-debuff body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_mass_debuff() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT23-035".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            3000,
            "9000 - 6000"
        );
    }

    // Declining the by-cost: nothing happens (no trash, no debuff, no chain).
    #[test]
    fn on_play_decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-035".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 9000, "no debuff");
        assert_eq!(c.players[0].security.len(), 2, "no trash");
    }

    // Q5293 fixtures: two token defs + a p0 Option creating them on the OPPONENT's side — the
    // "opponent Digimon played LATER this turn" entrants.
    static TOK8: CardDef = CardDef {
        number: "T-TOK8",
        name: "Tok8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        dp: CardNumber::new(8000),
        token: true,
        ..CardDef::EMPTY
    };
    static TOK6: CardDef = CardDef {
        number: "T-TOK6",
        name: "Tok6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        dp: CardNumber::new(6000),
        token: true,
        ..CardDef::EMPTY
    };
    static TOKEN_MAKER: CardDef = CardDef {
        number: "T-TOKMK",
        name: "TokenMaker",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::CreateToken {
                        player: 1,
                        token: "T-TOK8".into(),
                        count: 1,
                    },
                    crate::OpData::CreateToken {
                        player: 1,
                        token: "T-TOK6".into(),
                        count: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    // Q5293: the -6000 is a turn-wide OPPONENT-SIDE aura — an opponent Digimon entering LATER the
    // same turn also reads -6000 (a ≤6000-DP entrant drops to 0 and rule-deletes on entry), and
    // the aura lapses at turn end.
    #[test]
    fn q5293_debuff_covers_later_entrants_and_expires_at_turn_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &TOK8, &TOK6, &TOKEN_MAKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 15;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-035".into(), "T-TOKMK".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // 1) Play Dynasmon, pay the gate → the aura is up; the pre-existing OPP reads -6000.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 3000);
        // 2) LATER the same turn: create an 8000-DP and a 6000-DP token on the opponent's side.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let tok8_iid = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-TOK8"))
            .map(|i| i.iid)
            .expect("the 8000-DP later entrant is on the field");
        assert_eq!(
            crate::effective_dp(c, &reg, tok8_iid),
            2000,
            "Q5293: a later entrant reads the -6000 aura"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TOK6")),
            "Q5293: a 6000-DP later entrant drops to 0 DP and rule-deletes on entry"
        );
        // 3) Turn end (Pass hands over to p1's Main): the aura lapses — the surviving token
        // reads its printed 8000 again.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1, "the turn flipped");
        assert_eq!(
            crate::effective_dp(c, &reg, tok8_iid),
            8000,
            "the -6000 aura expired at turn end"
        );
        assert!(c.timed_auras().is_empty(), "the aura aged out at turn end");
    }

    // A 13000-DP Digimon security card — the Q5296 Security Digimon that would delete Dynasmon.
    static SEC13K: CardDef = CardDef {
        number: "T-SEC13K",
        name: "BigSecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // Q5296: attacking into a 13000-DP Security Digimon, Dynasmon's ＜Barrier＞ trashes its OWN top
    // security to survive; that own-security removal fires the [All Turns] box mid-attack →
    // ＜Sec A. +1＞ → the attack performs an ADDITIONAL security check (2 checked in total).
    #[test]
    fn q5296_barrier_trash_mid_attack_grants_additional_check() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SEC13K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-035"]));
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        // Tail = top: SEC13K is checked FIRST, the fillers only if a second check happens.
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into(), "T-SEC13K".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the ＜Barrier＞ prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "＜Barrier＞ kept Dynasmon on the field"
        );
        // Check 1 = SEC13K (battle → Barrier trash → [All Turns] ＜Sec A. +1＞ at the settle);
        // the live count re-read then performs check 2 (a filler). 3 → 1 left.
        assert_eq!(
            c.players[1].security.len(),
            1,
            "Q5296: the mid-attack ＜Sec A. +1＞ granted an ADDITIONAL check (2 checked)"
        );
        // The own box also recovered: 4 → 3 (＜Barrier＞ trash) → 4 (＜Recovery +1＞ at ≤3).
        assert_eq!(c.players[0].security.len(), 4);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // [All Turns] on the OPPONENT's turn: their effect trashing your security grants ＜Sec A. +1＞
    // that lasts "until YOUR turn ends" (through your next turn) + ＜Recovery＞.
    #[test]
    fn opponent_turn_removal_grants_seca_until_your_turn_ends() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-035"]));
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the §4-22 red colour source
        g.players[1].hand = vec!["T-TRASHER".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "trashed to 1, then ＜Recovery +1＞ back to 2"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "＜Sec A. +1＞ granted on the opponent's turn"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.duration, crate::DurationData::UntilEndOfTurnCount(_))),
            "the opponent-turn grant resolves to YOUR next turn-end (until your turn ends)"
        );
    }
}
