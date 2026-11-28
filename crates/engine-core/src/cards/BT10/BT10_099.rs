//! BT10-099 Healing Therapy（ヒーリングセラピー） — Yellow Option, play cost 2.
//! Effect: [Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains
//!         ＜Security Attack -1＞. If you have a [Venusmon] in play, 3 of your opponent's Digimon gain
//!         it instead.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `[Main]` / `[Security]` share ONE run ("[Security] Activate this card's [Main] effect"):
//!   grant ＜Security Attack -1＞ for `Duration::UntilNextTurn` ("until the end of your opponent's
//!   turn") to 1 opponent Digimon — or to 3 of them if the controller has a [Venusmon] in play. A
//!   negative ＜Security Attack＞ grant is `Op::GrantKeyword{ Kw::SecurityAttack(-1) }` (the negative
//!   ST10-05 precedent). The count is a board read of [Venusmon]; the targets are an up-to-N labeled
//!   mass pick (no candidate ⇒ no-op).

use crate::card_query::catalog::bt10_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_099::SEC_DOWN_PICK;

/// "a [Venusmon] in play" — the controller has a battle-area Digimon named [Venusmon].
fn venusmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn main_heal(ctx: &Ctx) -> RunResult {
    // 3 targets if you control a [Venusmon], else 1.
    let count = if controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| venusmon(d)) {
        3
    } else {
        1
    };
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "1 (or 3) of your opponent's Digimon" — up to N (fewer if the opponent has fewer): a labeled
    // mass pick, no yes/no gate. The effect is mandatory, so min = the available count up to N.
    let cap = (count as usize).min(pool.len()) as u8;
    let picks = ctx.pick_from_iids_prompt(pool, cap, cap, &SEC_DOWN_PICK)?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: picks,
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-099",
    name: "ヒーリングセラピー",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon gains ＜Security Attack -1＞. (This Digimon checks 1 fewer security cards.) If you have a [Venusmon] in play, 3 of your opponent's Digimon gain it instead.",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。自分の「ウェヌスモン」がいるとき、相手のデジモン1体の代わりに相手のデジモン3体に与える。",
                "【主要】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。場上存在我方的「維納斯獸」時，造成對方1隻數碼寶貝則替換成對方3隻數碼寶貝。",
                "【主要】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。当我方的场上存在“维纳斯兽”时，由给与对方的1只数码宝贝《安防攻击-1》效果改为给与对方的3只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_heal(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_heal(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VENUS: CardDef = CardDef {
        number: "T-VENUS",
        name: "ウェヌスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::SecurityAttack(1)],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] without [Venusmon]: exactly 1 opponent Digimon gets ＜Security Attack -1＞ (printed +1
    // − 1 = net 0 security checks).
    #[test]
    fn main_grants_one_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-099".into()];
        g.players[0].battle.push(inst(1, "T-YEL")); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[1].battle.push(inst(11, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // FOE 10 gained the ＜Security Attack -1＞ grant; FOE 11 did not.
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "targeted got −1"
        );
        assert!(
            !crate::has_keyword(e.committed(), &reg, 11, Property::SecurityAttack(-1)),
            "untargeted unaffected"
        );
    }

    // [Main] with a [Venusmon] in play: 3 opponent Digimon get the grant.
    #[test]
    fn main_grants_three_with_venusmon() {
        let reg = Registry::new(vec![&CARD, &VENUS, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-099".into()];
        g.players[0].battle.push(inst(1, "T-VENUS")); // [Venusmon] → 3 targets
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[1].battle.push(inst(11, "T-FOE"));
        g.players[1].battle.push(inst(12, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    e.answer_choice(Answer::Iids(vec![10, 11, 12]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        for iid in [10, 11, 12] {
            assert!(
                crate::has_keyword(e.committed(), &reg, iid, Property::SecurityAttack(-1)),
                "all 3 got −1"
            );
        }
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-YEL")); // p1 attacker
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[0].security = vec!["BT10-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // p0's [Security] targeted p1's attacker; it gained the −1 grant.
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "[Security] applied −1"
        );
    }
}
