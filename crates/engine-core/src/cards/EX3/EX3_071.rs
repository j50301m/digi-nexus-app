//! EX3-071 Laser Cannon（レーザーカノン） — Black Option, play cost 5, rarity U.
//! Effect: [Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of
//!         your opponent's Digimon. Stop trashing when you would trash a level 3 card or the
//!         Digimon's last card.) Then, delete 1 of your opponent's Digimon with a play cost of 5 or
//!         less.
//! Inherited: (none — Options have no inherited box)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]`/`[Security]` share ONE body: ＜De-Digivolve 1＞ 1 opponent Digimon (mandatory when one
//!   exists) → `Op::DeDigivolve { max: 1 }`. Then delete 1 opponent Digimon with EFFECTIVE play
//!   cost ≤5 → `Op::Delete` (mandatory when a target exists).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_071::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex3_071::DELETE_PICK;

fn delete_low_cost(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(5),
            false,
            &DELETE_PICK,
        )?
        .map(|iid| Op::Delete { iid })
        .into_iter()
        .collect(),
    ))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        .map(|iid| Op::DeDigivolve { iid, max: 1 })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        delete_low_cost(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| delete_low_cost(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX3-071",
    name: "レーザーカノン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(5),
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
                "[Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card.) Then, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【メイン】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。その後、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【主要】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Blacksrc",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Under4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Play cost 5 → a legal delete target.
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Play cost 6 → over the cap.
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: ＜De-Digivolve 1＞ a stacked opponent Digimon, then delete a ≤5-play-cost opponent
    // Digimon; the ≥6-play-cost one is not a legal delete target.
    #[test]
    fn main_dedigivolves_then_deletes_cheap() {
        let reg = Registry::new(vec![&CARD, &SRC, &L3, &L4, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 black source
        g.players[0].hand = vec!["EX3-071".into()];
        g.players[1].battle.push(inst(10, &["T-L3", "T-L4"])); // ＜De-Digivolve 1＞ target
        g.players[1].battle.push(inst(11, &["T-CHEAP"])); // play cost 5 → deletable
        g.players[1].battle.push(inst(12, &["T-PRICEY"])); // play cost 6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut dedigi_done = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if !dedigi_done {
                        dedigi_done = true;
                        e.answer_choice(Answer::Iids(vec![10])) // ＜De-Digivolve 1＞ the stacked one first
                    } else {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .and_then(|i| i.stack_top()),
                            Some(&"T-L3".to_string()),
                            "the delete pool is built after De-Digivolve"
                        );
                        assert!(
                            options.contains(&10),
                            "the newly exposed 3-cost top is a legal delete target"
                        );
                        // The delete pick — the 6-cost Digimon (12) is never a target.
                        assert!(
                            !options.contains(&12),
                            "the 6-cost Digimon is not a delete target"
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let dd = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10 present");
        assert_eq!(
            dd.stack(),
            &["T-L3".to_string()],
            "＜De-Digivolve 1＞ peeled the top card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤5-play-cost Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 6-play-cost Digimon survives"
        );
    }

    // [Security]: p0 attacks, p1's revealed Laser Cannon runs [Main] against p1's opponent (p0).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PRICEY, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PRICEY"])); // p0 attacker (play cost 6 → not a delete target)
        g.players[0].battle.push(inst(2, &["T-CHEAP"])); // p0's ≤5 Digimon — the [Security] [Main] delete target
        g.players[1].security = vec!["EX3-071".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Security] [Main] deleted the attacking side's ≤5-play-cost Digimon"
        );
    }
}
