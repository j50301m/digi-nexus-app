//! BT23-077 Sistermon Ciel（シスタモン ノワール） — Digimon / White / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Puppet]/[CS].
//! Digivolve: (none printed).
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] Delete 1 of your opponent's Digimon with a play cost of 4 or less.
//!   [All Turns] When this Digimon suspends, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   〈ルール〉名称:「シスタモン シエル」としても扱い、特徴:属性「データ種」を持つ。
//! [Inherited] (none) / [Security] (none)
//! Q&A: (no official Q&A)
//!
//! References: Q759, §16-12, §2-3-4, §2-3-4-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_077::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt23_077::DELETE_PICK;

/// `[On Play]`: delete 1 opponent Digimon with a play cost of 4 or less (mandatory).
fn on_play_delete_cost4(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(4),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns]` (`When::WhenSuspended`, self): ＜De-Digivolve 1＞ 1 opponent Digimon (mandatory).
fn on_self_suspend_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT23-077",
    name: "シスタモン ノワール",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::CS],
    rule_traits: &["データ種"],
    also_named: &["シスタモン シエル"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【登場時】登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【登场时】消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon suspends, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】このデジモンがレストしたとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】此數碼寶貝休息時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】当此数码宝贝转换为休息状态时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete_cost4(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_suspend_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LOW3: CardDef = CardDef {
        number: "T-L3",
        name: "Lowthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An own Main driver suspending the fixed iid 1.
    static SUS1: CardDef = CardDef {
        number: "T-SUS1",
        name: "Susonemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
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
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // The (Rule) box: also treated as [Sistermon Noir] with the [Virus] trait; ＜Blocker＞ printed.
    #[test]
    fn rule_box_name_alias_and_virus_trait() {
        assert!(
            crate::test_name_is(&CARD, "シスタモン シエル"),
            "(Rule) name alias"
        );
        assert!(
            crate::test_name_is(&CARD, "シスタモン ノワール"),
            "the printed name still matches"
        );
        // Q760: both attributes, one at a time — three traits in all.
        assert!(
            test_base_traits(&CARD).any(|t| t == "ウィルス種"),
            "the printed ウィルス種 in the effective view"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "データ種"),
            "the 〈ルール〉-granted データ種 in the effective view"
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Play]: only the cost ≤ 4 opponent Digimon is offered and deleted.
    #[test]
    fn on_play_deletes_cost_4_or_less() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-077".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the play cost ≤ 4 Digimon is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 stayed"
        );
    }

    // [All Turns] on suspend: ＜De-Digivolve 1＞ trashes the top stacked card of the picked
    // opponent Digimon.
    #[test]
    fn on_suspend_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP5, &LOW3, &SUS1]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-077"]));
        g.players[0].battle.push(inst(9, &["T-SUS1"]));
        g.players[1].battle.push(inst(10, &["T-L3", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(
            opp.stack(),
            vec!["T-L3".to_string()],
            "＜De-Digivolve 1＞ trashed the top stacked card"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-O5"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "this Digimon really suspended"
        );
    }
}
