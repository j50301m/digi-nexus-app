//! BT20-050 HoverEspimon（ホバーエスピモン） — Digimon / Black·Blue / Lv.4 / DP 4000 / play cost 4 / Champion / Virus /
//!   [Cyborg]·[LIBERATOR].
//! Digivolve: BlackBlue 3 from Lv.3 (an OR — a black OR a blue Lv.3 source, cost 3 each).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Cyborg]/[Machine] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] Flip your opponent's top face-down security card face up.
//!   [End of Attack] [Once Per Turn] ＜Draw 1＞
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q4370 — if the opponent's TOP security card is ALREADY face up, the [When Digivolving] flips
//!   the 2nd (next face-DOWN) card down the stack. Q4371/4372/4373/4374 govern face-up security cards
//!   generally (they remain revealed; checks/[Security] effects still apply; a shuffle re-hides them).

use crate::cards::prelude::*;

/// `[When Digivolving]` (N5): flip the OPPONENT's top face-down security card face up (Q4370).
fn when_digivolving_flip(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::FlipSecurityFaceUp {
        player: 1 - ctx.controller,
    }]))
}

/// `[End of Attack][Once Per Turn]` ＜Draw 1＞: a mandatory draw (the [OPT] is the limiter, not a gate).
fn end_of_attack_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-050",
    name: "ホバーエスピモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Blue]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Cyborg]/[Machine] trait: Cost 2 — two OR lines
        // (Cyborg OR Machine), since the engine ANDs all `req.traits`.
        DigivolveReq {
            level: Some(3),
            traits: &["サイボーグ型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["マシーン型"],
            cost: 2,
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
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] ＜Draw 1＞",
                "【アタック終了時】[ターンに1回]≪1ドロー≫",
                "【攻擊結束時】［每回合1次］《1抽》",
                "【攻击结束时】[每回合1次]《抽1张卡》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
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
    ],
    effects: &[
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
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_draw(ctx),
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

    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Cyborg] source — pays the special cost-2 line.
    static CYBORG3: CardDef = CardDef {
        number: "T-CYB3",
        name: "Cyborg3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_is_two_single_colour_or_lines_plus_two_trait_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        // The [Cyborg]/[Machine] special is two SEPARATE single-trait lines (engine ANDs traits).
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["サイボーグ型"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["マシーン型"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.traits.len() <= 1),
            "no AND-trait line"
        );
    }

    // [When Digivolving] (N5): the opponent's top face-down security card is flipped face up.
    #[test]
    fn digivolving_flips_opponent_top_security_face_up() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // black Lv.3 source
        g.players[0].hand = vec!["BT20-050".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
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

    // The special [Cyborg] cost-2 line: a Lv.3 [Cyborg] source pays 2.
    #[test]
    fn special_cyborg_line_costs_two() {
        let reg = Registry::new(vec![&CARD, &CYBORG3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CYB3"]));
        g.players[0].hand = vec!["BT20-050".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The black [Cyborg] source matches the black cost-3 line AND the [Cyborg] cost-2 line →
            // the engine raises a ChooseMode; pick the cheapest (cost 2).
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
            Some("BT20-050")
        );
        assert_eq!(
            c.memory,
            5 - 2,
            "the cheaper special [Cyborg] line paid cost 2 (memory 5 → 3)"
        );
    }

    // box1 [End of Attack][OPT] ＜Draw 1＞: attacking draws 1 card at the end of the attack.
    #[test]
    fn end_of_attack_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT20-050"]);
        atk.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ at the end of the attack"
        );
    }

    // inherited [All Turns] +1000 DP.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 30;
        // HoverEspimon is the digivolution card (index 0), a filler is the active top (index 1):
        // the inherited [All Turns] +1000 DP applies to the carrier.
        g.players[0].battle.push(inst(1, &["BT20-050", "T-FILL"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            2000 + 1000,
            "inherited [All Turns] +1000 DP to the carrier (filler base 2000)"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::Always, 1000);
    }
}
