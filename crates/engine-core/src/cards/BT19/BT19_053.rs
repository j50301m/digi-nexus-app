//! BT19-053 QueenBeemon（クイーンビーモン） — Green/Black Digimon / Lv.6 / DP 12000 / play 12 /
//!   digivolve Green/Black 4 from Lv.5 / Mega / Virus / [Cyborg]/[X Antibody]/[Royal Base]/[LIBERATOR].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Royal Base] trait: Cost 3
//!         ＜Alliance＞
//!         [When Attacking] [Once Per Turn] You may play 1 [Royal Base] trait Digimon card from your
//!           face-up security cards with the play cost reduced by 8.
//!         [All Turns] When any of your [Royal Base] trait Digimon would leave the battle area other
//!           than in battle, you may place those Digimon face up as the bottom security cards.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q3106 — the [When Attacking] effect plays the Digimon DURING this card's attack, so this card's
//!     ＜Alliance＞ may still suspend the just-played Digimon (it is a friendly Digimon by then).
//!   Q3107 — the [All Turns] effect ALSO triggers when this card itself would leave the battle area
//!     other than in battle (this card has the [Royal Base] trait).
//!   Q3108 — when multiple of your [Royal Base] Digimon would leave at the same time, you may place ALL
//!     of them face-up at the bottom; the effect affects all without having to choose which.
//!   Q3109/Q3110/Q3111/Q3112 — a face-up security card stays revealed (its `[Security]` effects still
//!     trigger on a check); shuffling the stack turns every face-up card face down again.

use crate::card_query::catalog::bt19_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_053::PLAY_GATE;
use crate::decision::prompt::catalog::bt19_053::PLAY_PICK;
use crate::decision::prompt::catalog::bt19_053::REDIRECT_GATE;

/// A [Royal Base]-trait Digimon card (rule-trait aware).
fn royal_base_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && matches_royal_base_digimon(d)
}

fn matches_royal_base_digimon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt19_053::PRINTED_1.matches(&d)
}

/// `[When Attacking][Once Per Turn]`: optionally play a face-up [Royal Base] from security, cost -8.
fn attack_play_from_security(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .security_face_up(p)
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| royal_base_digimon(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "you may" — labeled yes/no gate (offered iff a candidate exists), then a mandatory pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                p,
                CardZone::Security,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::PrintedCost { discount: 8 },
            player: p,
            zone: Zone::Security,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Q3108: all qualifying Digimon move together.
fn leave_redirect(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            !m.battle
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && d.matches_trait(&query::PRINTED_1)
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::FieldToSecurity {
            targets,
            top: false,
            face_up: true,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-053",
    name: "クイーンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // The printed Green/Black Lv.5 line = two single-colour OR lines (§4-24). Blue/Yellow is
        // what the `_P2` face prints; the card and its own colours say Green/Black.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Royal Base] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    // (Rule) Trait: Has [Insectoid] Type.
    rule_traits: &["昆虫型"],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 [Royal Base] trait Digimon card from your face-up security cards with the play cost reduced by 8.",
                "【アタック時】[ターンに1回]自分の表向きのセキュリティから、特徴に「ローヤルベース」を持つデジモンカード1枚を支払う登場コスト-8で登場できる。",
                "【攻擊時】［每回合1次］從我方安全區正面朝上的卡片中，1張擁有「皇家基地」特徵的數碼寶貝卡耗費登場消耗值-8即可登場。",
                "【攻击时】[每回合1次]可以从我方正面朝上的安防卡牌中，以需支付的登场费用-8登场1张拥有“皇家基地”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Royal Base] trait Digimon would leave the battle area other than in battle, you may place those Digimon face up as the bottom security cards.",
                "【お互いのターン】特徴に「ローヤルベース」を持つ自分のデジモンがバトル以外でバトルエリアを離れるとき、そのデジモンをセキュリティの下に表向きで置ける。",
                "【雙方回合】我方擁有「皇家基地」特徵的數碼寶貝因對戰以外的原因離開戰鬥區時，可將該數碼寶貝正面朝上放置在安全區下面。",
                "【双方的回合】当我方拥有“皇家基地”特征的数码宝贝因战斗以外的方式将要离开战斗区时，可以将该数码宝贝正面朝上置于安防区最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack_play_from_security(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| leave_redirect(ctx),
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
        name: "Cannonbeemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static RB_LOW: CardDef = CardDef {
        number: "T-RBLOW",
        name: "Funbeemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6), // 6 - 8 = floored 0 → free play
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // An opponent effect that deletes p0's iid 5 by effect (a non-battle leave → the redirect window).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Plain Lv.5 sources for the standard digivolve lines, one per printed colour.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-U5",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // The engine file carried Blue/Yellow — the `_P2` face's values, which the crawler had let
    // overwrite the card's own. Swap the two `DigivolveReq` colours back to Blue/Yellow to fail.
    #[test]
    fn the_standard_lines_are_the_printed_green_and_black() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &BLACK5, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[0].battle.push(inst(2, &["T-B5"]));
        g.players[0].battle.push(inst(3, &["T-U5"]));
        g.players[0].hand = vec!["BT19-053".into()];
        g.players[0].deck = vec!["T-G5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        for (target, colour) in [(1, "green"), (2, "black")] {
            assert!(
                legal.contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target,
                }),
                "a {colour} Lv.5 rides the printed cost-4 line"
            );
        }
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 3,
            }),
            "a blue Lv.5 does NOT — blue is what the _P2 face prints, not the card"
        );
    }

    // [When Attacking]: play a face-up [Royal Base] from security with the play cost reduced by 8.
    #[test]
    fn attack_plays_royal_base_from_face_up_security() {
        let reg = Registry::new(vec![&CARD, &RB_LOW, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-053"])); // QueenBeemon attacks
        g.players[0].security = vec![SecCard::up("T-RBLOW".into())]; // a face-up [Royal Base] in security
        g.players[1].security = vec!["T-RBLOW".into()]; // a security card so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RBLOW")),
            "the [Royal Base] was played from face-up security (cost 6 − 8 → free)"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-RBLOW"),
            "it left the security stack"
        );
    }

    // N2 redirect: an opponent effect deletes p0's [Royal Base] → it is placed face-up at the bottom of
    // p0's security instead (the delete is replaced). Also a revert-proof for the recursion gate: this
    // line drives the actual `Op::FieldToSecurity` replacement and MUST terminate (no infinite re-poll).
    #[test]
    fn royal_base_leave_redirected_to_face_up_bottom_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 deletes p0's [Royal Base]
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(9, &["BT19-053"])); // QueenBeemon (its [All Turns] is live)
        g.players[0].battle.push(inst(5, &["T-SRC5"])); // a [Royal Base] that will be deleted
        g.players[0].security = vec!["T-SRC5".into()]; // an existing (face-down) security card
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the redirect gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 5),
            "the [Royal Base] left the battle area"
        );
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-SRC5"),
            "it was placed at the BOTTOM (index 0) of security"
        );
        assert!(c.players[0].security[0].faceup, "placed FACE UP");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-SRC5"),
            "it did NOT go to the trash (leave replaced)"
        );
    }

    // Gate: declining the redirect lets the [Royal Base] leave normally (to the trash).
    #[test]
    fn declining_redirect_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &SRC5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(9, &["BT19-053"]));
        g.players[0].battle.push(inst(5, &["T-SRC5"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the redirect
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 5),
            "the [Royal Base] was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SRC5"),
            "it went to the trash (declined)"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-SRC5"),
            "NOT placed in security"
        );
    }
}
