//! BT3-093 Davis Motomiya（本宮大輔） — Blue Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 blue and 1 green Digimon card among
//!           them to your hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §8-1-3.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_093::GROUP_BLUE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_093::GROUP_GREEN_DIGIMON;

use crate::decision::prompt::catalog::bt3_093::REVEAL_BLUE_PROMPT;
use crate::decision::prompt::catalog::bt3_093::REVEAL_GREEN_PROMPT;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the blue add and the green add are roles over the same reveal — "a
            // dual-colour card taken as the blue one can't also be the green one" (two distinct cards) is
            // the window's unconditional cross-role exclusion.
            let blue_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Blue)
            });
            let green_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_BLUE_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BLUE_DIGIMON.clone()),
                            eligible: joint_first_role_cands(&blue_offsets, &green_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_GREEN_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREEN_DIGIMON.clone()),
                            eligible: green_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-093",
    name: "本宮大輔",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】自分のメモリーが2以下のとき、3にする。",
                "【我方回合開始時】我方的記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 blue and 1 green Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の青と緑のデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方的卡組最上面翻開3張卡片。將其中藍色和綠色的數碼寶貝卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张蓝色数码宝贝卡牌和1张绿色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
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

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [On Play] reveal 3: a blue + a green Digimon → both to hand, the red filler to the deck bottom.
    #[test]
    fn on_play_adds_blue_and_green() {
        let reg = Registry::new(vec![&CARD, &BLUE, &GREEN, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-093".into()];
        // tail = top: the revealed top 3 are BLUE(o0), GREEN(o1), RED(o2).
        g.players[0].deck = vec!["T-RED".into(), "T-GREEN".into(), "T-BLUE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the blue role takes option 0, the green role option 1.
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BLUE".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREEN".to_string())
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-RED".to_string()),
            "red filler to deck bottom"
        );
    }

    // Overlap edge (revert-proof): a blue/green DUAL taken as the BLUE role cannot also be the
    // green role's pick — the merged window's unconditional cross-role exclusion rejects the
    // double-take and forces a SEPARATE green card (two distinct cards).
    #[test]
    fn on_play_dual_taken_as_blue_excludes_it_from_green() {
        let reg = Registry::new(vec![&CARD, &DUAL, &GREEN, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-093".into()];
        // revealed: DUAL(o0, blue+green), GREEN(o1), RED(o2). Blue group = {0}; green group = {0,1}.
        g.players[0].deck = vec!["T-RED".into(), "T-GREEN".into(), "T-DUAL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Revert-proof exclusion assertion, merged form: the DUAL (option 0) taken by the blue
        // role cannot also answer the green role — the window drops the double-take and re-asks.
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![0]])),
            StepResult::AwaitDecision,
            "the DUAL taken as blue cannot also be the green pick"
        );
        // blue role = DUAL (option 0), green role = the separate GREEN (option 1).
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DUAL".to_string()),
            "dual added as the blue"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREEN".to_string()),
            "separate green added"
        );
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3. Drive the Unsuspend start-of-turn hook.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "BT3-093"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Security]: a checked Davis is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-RED")); // attacker
        g.players[0].security = vec!["BT3-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT3-093".to_string()]),
            "Davis entered the field as a Tamer from security"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "パイルドラモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DRAGONKIN],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "ブイモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::MINI_DRAGON],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT3-093".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }
}
