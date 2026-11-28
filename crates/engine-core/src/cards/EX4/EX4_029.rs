//! EX4-029 Antylamon（アンティラモン） — Digimon / Yellow·Green / Lv.5 / DP 8000 / play cost 8 / Ultimate / Data /
//!   [Holy Beast]/[Deva]. Digivolve: Yellow/Green 4 from Lv.4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from Lv.4 2-color w/green
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//!   [End of Attack] If you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top
//!     card of your deck on top of your security stack.)
//! [Inherited]
//!   [End of Attack] [Once Per Turn] If you have another suspended Digimon in play, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - inherited `[End of Attack][Once Per Turn]`: another suspended own Digimon → 1 opponent -2000 DP.
//!
//! References: Q1728, Q2226.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_029::DEBUFF_PICK;

/// Top `[End of Attack]`: with ≤3 security cards, place the top deck card on top of security.
fn end_of_attack_recovery(ctx: &Ctx) -> RunResult {
    let at_or_below_3 = ctx.game.security_len(ctx.controller) <= 3;
    if !at_or_below_3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Inherited `[End of Attack][Once Per Turn]`: another of your suspended Digimon → 1 opponent -2000 DP.
fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    let have_other_suspended = !ctx
        .all_digimons(Filter::your_digimon().suspended(true).exclude(me))
        .is_empty();
    if !have_other_suspended {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-029",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] 3 from Lv.4 2-color w/green — the colour half asks the
    // source AS IT STANDS (printed ∪ AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(4) && source_is_two_colour_with_green(d)),
        cost: 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] If you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【アタック終了時】自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
                "【攻擊結束時】若我方安全區卡片在3張以下，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【攻击结束时】若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If you have another suspended Digimon in play, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック終了時】[ターンに1回]他のレスト状態の自分のデジモンがいるなら、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊結束時】［每回合1次］若場上存在我方其他休息狀態的數碼寶貝，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击结束时】[每回合1次]若我方场上存在其它处于休息状态的数码宝贝，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_recovery(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Top [End of Attack] ＜Recovery +1 (Deck)＞ at ≤3 security: attacking adds the deck top to security.
    #[test]
    fn end_of_attack_recovery_at_low_security() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-G4", "EX4-029"], false)); // Antylamon attacker
        g.players[0].security = vec![]; // 0 security (≤3)
        g.players[0].deck = vec!["T-G4".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"], true)); // suspended target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline Alliance etc.
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "＜Recovery +1 (Deck)＞ added the top deck card to security"
        );
    }

    // Inherited [End of Attack][OPT]: with another suspended ally, an opponent loses 2000 DP. The
    // host (over an Antylamon digivolution card) beats a weak target so it survives to fire
    // [End of Attack]; the -2000 lands on a SEPARATE surviving opponent.
    #[test]
    fn inherited_debuffs_when_another_suspended() {
        let reg = Registry::new(vec![&CARD, &ALLY, &OPP, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // EX4-029 buried → inherited live; host top is T-ALLY (4000).
        g.players[0]
            .battle
            .push(inst(1, &["EX4-029", "T-ALLY"], false)); // host/attacker (4000)
        g.players[0].battle.push(inst(2, &["T-ALLY"], true)); // another suspended ally
        g.players[0].security = vec!["T-OPP".into(); 5]; // >3 → top recovery does nothing
        g.players[1].battle.push(inst(3, &["T-WEAK"], true)); // weak suspended target (1000 → deleted)
        g.players[1].battle.push(inst(4, &["T-OPP"], true)); // the -2000 target (7000, survives)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(3),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&4) => {
                    e.answer_choice(Answer::Iids(vec![4]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 4),
            5000,
            "the opponent lost 2000 DP (7000 → 5000)"
        );
    }

    // ── : "[Digivolve] 3 from Lv.4 2-color w/green" ──────────────────────────────────────

    static GREEN_YELLOW4: CardDef = CardDef {
        number: "T-GY4",
        name: "Greenyellowfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_BLUE4: CardDef = CardDef {
        number: "T-RB4",
        name: "Redbluefour",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW_RED4: CardDef = CardDef {
        number: "T-GYR4",
        name: "Threecolourfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW3: CardDef = CardDef {
        number: "T-GY3",
        name: "Greenyellowthree",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW5: CardDef = CardDef {
        number: "T-GY5",
        name: "Greenyellowfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Q1728's shape: PRINTED mono-green, an effect treats it as yellow too.
    fn also_yellow(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Yellow)]
    }
    static GREEN_ALSO_YELLOW4: CardDef = CardDef {
        number: "T-G4Y",
        name: "Greenalsoyellowfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_yellow),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-029 from hand onto a field source whose top is `source`
    /// (battle area, or breeding when `in_breeding`). Returns the memory the engine charged — the
    /// SDC line is the only cost-3 line and the printed lines cost 4, so the number says which line
    /// was taken — or `None` when no line accepts the source (the action is not even legal). With
    /// two distinct costs offered the script takes the cheapest, as a player would.
    fn memory_paid_from(source: &'static CardDef, in_breeding: bool) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        let src = inst(1, &[source.number], false);
        if in_breeding {
            g.players[0].breeding.push(src);
        } else {
            g.players[0].battle.push(src);
        }
        g.players[0].hand = vec!["EX4-029".into()];
        g.players[0].deck = vec![source.number.into()]; // the §8-1-3 draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        if !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
        {
            return None;
        }
        let preview = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
            .expect("a digivolve previews a cost");
        let script: Vec<Answer> = if preview.min < preview.max {
            vec![Answer::Number(0)] // the cheapest of the offered lines
        } else {
            Vec::new()
        };
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &script);
        let c = e.committed();
        let field = if in_breeding {
            &c.players[0].breeding
        } else {
            &c.players[0].battle
        };
        assert!(
            field
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-029")),
            "the digivolve completed: EX4-029 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: the line used to be a plain "green Lv.4", so a MONO-green source was
    // sold the cost-3 SDC. Revert to that line and this reads Some(3).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&GREEN4, false),
            Some(4),
            "mono-green Lv.4: only the printed green line (4) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_YELLOW4, false),
            Some(3),
            "green+yellow Lv.4: the SDC (3) is offered beside the printed lines (4)"
        );
    }

    #[test]
    fn sdc_refuses_two_colours_without_green() {
        assert_eq!(
            memory_paid_from(&RED_BLUE4, false),
            None,
            "red+blue Lv.4: neither the SDC nor a printed line accepts it"
        );
    }

    // Q1728 (BT8-040): a colour an effect added makes the Digimon "treated as having two colors".
    // Only the instance read can see it — the printed def says mono-green.
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&GREEN_ALSO_YELLOW4, false),
            Some(3),
            "printed mono-green + AddColor(Yellow) Lv.4 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_YELLOW_RED4, false),
            Some(4),
            "green+yellow+red Lv.4: printed lines only (4), the SDC is not offered"
        );
    }

    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_YELLOW3, false), None, "Lv.3");
        assert_eq!(memory_paid_from(&GREEN_YELLOW5, false), None, "Lv.5");
    }

    // The printed requirement circles are untouched by the move.
    #[test]
    fn printed_yellow_line_unchanged() {
        assert_eq!(
            memory_paid_from(&ALLY, false),
            Some(4),
            "mono-yellow Lv.4: the printed yellow line (4)"
        );
    }

    // A `[Special Digivolution Condition]` is a condition, not an effect, so the breeding area
    // honours it (§3-4-7-3) — and a breeding source has its printed colours to be counted.
    #[test]
    fn sdc_is_honoured_for_a_breeding_area_source() {
        assert_eq!(
            memory_paid_from(&GREEN_YELLOW4, true),
            Some(3),
            "green+yellow Lv.4 in the breeding area still takes the SDC (3)"
        );
    }
}
