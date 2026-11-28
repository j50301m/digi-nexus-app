//! BT20-052 Oblivimon（オブリビモン） — Digimon / Black·Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Cyborg]·[LIBERATOR].
//! Digivolve: BlackBlue 4 from Lv.4 (an OR — a black OR a blue Lv.4 source, cost 4 each).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Cyborg]/[Machine] trait: Cost 3.
//! [Effect]
//!   {Security} [End of Opponent's Turn] Play this card without paying the cost.
//!   [When Digivolving] Flip your opponent's top face-down security card face up.
//!   [Your Turn] When your Digimon check face-up security cards, you may place this Digimon's top
//!     stacked card face up as the bottom security card.
//! [Inherited]
//!   [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//! Q&A: Q4375 — if the opponent's TOP security card is ALREADY face up, the [When Digivolving] flips the
//!   2nd (next face-DOWN) card. Q4376/4377/4378/4379 govern face-up security cards generally. Q4380 —
//!   ordering of simultaneous security-check triggers ([Security] first, then turn-player's). Q4381 — if
//!   this attacks and a face-up security card is checked, then this [Your Turn] effect places its top
//!   card face-up at the security bottom, the under-card's [End of Attack] STILL triggers. Q4719 — if this card's {Security} effect
//!   plays it and your security drops to 0 while the opponent's attack against the player succeeds, you
//!   LOSE the game (the played card left security; the §6 win-check still applies).

use crate::cards::prelude::*;

fn security_eot_play(ctx: &Ctx) -> RunResult {
    let Some((player, index)) = ctx.security_slot() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaySecurityCardSelf {
        player,
        index,
    }]))
}

use crate::decision::prompt::catalog::bt20_052::PLACE_GATE;

/// `[When Digivolving]` (N5): flip the OPPONENT's top face-down security card face up (Q4375).
fn when_digivolving_flip(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::FlipSecurityFaceUp {
        player: 1 - ctx.controller,
    }]))
}

/// `[Your Turn]` N6 board reactor: when your Digimon check face-up security, MAY place THIS Digimon's
/// top stacked card (itself) face up as the bottom security card.
fn when_check_face_up_security(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLACE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid: me,
        top: false, // place at the BOTTOM of the security stack
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-052",
    name: "オブリビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Blue]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Cyborg]/[Machine] trait: Cost 3 — two OR lines
        // (Cyborg OR Machine), since the engine ANDs all `req.traits`.
        DigivolveReq {
            level: Some(4),
            traits: &["サイボーグ型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["マシーン型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[When Digivolving] Flip your opponent's top face-down security card face up.",
                "【進化時】相手の裏向きのセキュリティを上から1枚表向きにする。",
                "【進化時】從對方背面朝上的安全區最上面將1張卡片翻成正面朝上。",
                "【进化时】将对方安防区最上方1张正面朝下的卡牌变为正面朝上。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon check face-up security cards, you may place this Digimon's top stacked card face up as the bottom security card.",
                "【自分のターン】自分のデジモンが表向きのセキュリティをチェックしたとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置ける。",
                "【我方回合】我方數碼寶貝確認正面朝上的安全區卡片時，將疊放在此數碼寶貝最上面的1張卡片正面朝上放置在安全區下面。",
                "【我方的回合】当我方数码宝贝判定正面朝上的安防卡牌时，可以将重叠于此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [End of Opponent's Turn]",
                "[セキュリティ]【相手のターン終了時】",
                "［安全區］【對方回合結束時】",
                "[安防]【对方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Opponent's Turn] Play this card without paying the cost.",
                "[セキュリティ]【相手のターン終了時】このカードをコストを支払わずに登場させる。",
                "［安全區］【對方回合結束時】這張卡片不需耗費消耗值即可登場。",
                "[安防]【对方的回合结束时】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_eot_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_flip(ctx),
            },
        ),
        Effect::new(
            When::WhenYouCheckFaceUpSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_check_face_up_security(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Machine] source — pays the special cost-3 line.
    static MACHINE4: CardDef = CardDef {
        number: "T-MACH4",
        name: "Machine4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain Option in security — just checked + trashed (no [Security] effect).
    static SEC_OPT: CardDef = CardDef {
        number: "T-SECOPT",
        name: "SecOpt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_two_lines_plus_two_trait_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["サイボーグ型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["マシーン型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.traits.len() <= 1),
            "no AND-trait line"
        );
    }

    // [When Digivolving] (N5): the opponent's top face-down security card is flipped face up.
    #[test]
    fn digivolving_flips_opponent_top_security_face_up() {
        let reg = Registry::new(vec![&CARD, &BLACK4, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"])); // black Lv.4 source
        g.players[0].hand = vec!["BT20-052".into()];
        g.players[0].deck = vec!["T-B4".into()]; // §8-1-3 draw
        g.players[1].security = vec![
            SecCard::down("T-SECOPT".into()),
            SecCard::down("T-SECOPT".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.last().is_some_and(|s| s.faceup),
            "the opponent's top security card is now face up"
        );
    }

    // The special [Machine] cost-3 line: a Lv.4 [Machine] source pays 3.
    #[test]
    fn special_machine_line_costs_three() {
        let reg = Registry::new(vec![&CARD, &MACHINE4, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MACH4"]));
        g.players[0].hand = vec!["BT20-052".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].security = vec![SecCard::down("T-SECOPT".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // black [Machine] source matches the black cost-4 line AND the [Machine] cost-3 line →
            // the engine raises a ChooseMode; pick the cheapest (cost 3).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT20-052")
        );
        assert_eq!(
            c.memory,
            8 - 3,
            "the cheaper special [Machine] line paid cost 3 (memory 8 → 5)"
        );
    }

    // N6 board reactor: when YOUR Digimon (here Oblivimon attacking) checks a FACE-UP security card,
    // you may place Oblivimon's own top card (itself) face up at the security bottom.
    #[test]
    fn n6_places_self_on_security_bottom_on_face_up_check() {
        let reg = Registry::new(vec![&CARD, &OWN, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        // Oblivimon is the attacker (the checker) AND carries the N6 box.
        g.players[0].battle.push(inst(1, &["T-OWN", "BT20-052"])); // OWN under, Oblivimon top
        // The opponent's only security card is FACE UP → the check is a face-up check.
        g.players[1].security = vec![SecCard::up("T-SECOPT".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place self on sec bottom
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Oblivimon left the field as a top card (placed onto its OWNER's security, face up, bottom).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Oblivimon's top card was placed onto its owner's security"
        );
        assert!(
            c.players[0]
                .security
                .first()
                .is_some_and(|s| s.faceup && s.card == "BT20-052"),
            "Oblivimon placed face up at the BOTTOM of its own security"
        );
    }

    // N6 does NOT fire on a FACE-DOWN security check.
    #[test]
    fn n6_does_not_fire_on_face_down_check() {
        let reg = Registry::new(vec![&CARD, &OWN, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-OWN", "BT20-052"]));
        g.players[1].security = vec![SecCard::down("T-SECOPT".into())]; // FACE DOWN
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut any_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !any_gate,
            "no N6 placement offered on a face-DOWN security check"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Oblivimon stays on the field"
        );
    }

    // G-A: the {Security}[End of Opponent's Turn] box plays Oblivimon from its OWNER's
    // security to the battle area for free at the END of the opponent's turn (Q4719). Oblivimon has
    // no [On Play], so the play is a clean field entry.
    #[test]
    fn security_eot_self_play_at_opponent_turn_end() {
        let reg = Registry::new(vec![&CARD, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT (p1) is the turn player → it's p0's "opponent's turn"
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // on p1's side; Pass flips it and ends p1's turn
        g.next_iid = 30;
        // p0 (the security owner) has Oblivimon face-down in security.
        g.players[0].security = vec![SecCard::up("BT20-052".into())];
        g.players[0].deck = vec!["T-SECOPT".into(); 5];
        g.players[1].deck = vec!["T-SECOPT".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "Oblivimon left p0's security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-052".to_string()]),
            "Oblivimon played itself to its owner's battle area at the opponent's turn-end"
        );
    }

    // §15-14-5: this card is face up IN the security stack, so a play lock leaves it there. The
    // §13-1-8-4 "trash it instead" (Q1774) belongs to a card the CHECK has already pulled off the
    // stack; nothing checked this one.
    #[test]
    fn a_play_lock_leaves_this_card_in_the_security_stack() {
        let reg = Registry::new(vec![&CARD, &SEC_OPT, &crate::cards::card_bt9_033::CARD]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT (p1) is the turn player → it's p0's "opponent's turn"
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // on p1's side; Pass flips it and ends p1's turn
        g.next_iid = 30;
        g.players[1].battle.push(inst(20, &["BT9-033"])); // Pillomon: no effect-plays for anyone
        g.players[0].security = vec![SecCard::up("BT20-052".into())];
        g.players[0].deck = vec!["T-SECOPT".into(); 5];
        g.players[1].deck = vec!["T-SECOPT".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.refusals()
                .contains(&Refusal::new(None, FailReason::PlayerLocked)),
            "the lock refused the play: {:?}",
            e.refusals()
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .iter()
                .map(|s| s.card.clone())
                .collect::<Vec<_>>(),
            vec!["BT20-052".to_string()],
            "the card never left the security stack"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "and it was not trashed: {:?}",
            c.players[0].trash
        );
        assert!(
            c.players[0].battle.is_empty(),
            "nothing was played to the field"
        );
    }

    // inherited [Your Turn] attack-target lock, active only on the controller's turn.
    #[test]
    fn inherited_attack_target_lock_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-052", "T-TOP"])); // Oblivimon as a digivolution card
        g.turn = 0;
        crate::persistent_test_support::assert_block_prevented(&g, &reg, 1, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }
}
