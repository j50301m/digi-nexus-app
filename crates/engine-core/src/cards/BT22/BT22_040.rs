//! BT22-040 Cendrillmon（サンドリモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.5: Cost 3.
//! [Effect]
//!   ＜Overclock ([Puppet] Trait)＞
//!   [On Play] [When Digivolving] You may play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/
//!     "[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.")
//!   [All Turns] [Once Per Turn] When any of your other Digimon are deleted, you may activate 1 of
//!     this Digimon's [When Digivolving] effects.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §16-34.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_040::PLAY_FAMILIAR_GATE;

/// `[On Play]/[When Digivolving]` (and the re-activation): optionally play 1 [Familiar] Token.
fn play_one_familiar(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLAY_FAMILIAR_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT22-Familiar-Token".to_string(),
        count: 1,
    }]))
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when one of your OTHER Digimon is deleted, you
/// may re-activate this Digimon's `[When Digivolving]` effect (= play 1 [Familiar] Token).
fn on_other_deleted_reactivate(ctx: &ActivationCtx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    play_one_familiar(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-040",
    name: "サンドリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/\"[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.\")",
                "【登場時】【進化時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場できる。",
                "【登場時】【進化時】1隻「使役魔」（數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。）的指示物可以登場。",
                "【登场时】【进化时】可以登场1只“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon are deleted, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンが消滅したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝消滅時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，可以发动此数码宝贝的1个【进化时】效果。",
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
                run: |ctx| play_one_familiar(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_one_familiar(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted_reactivate(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_familiar_token::CARD as FAMILIAR;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // self-delete on activation → drives the OnAnyDeletion re-activation.
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        ctx.self_iid
                            .clone()
                            .clone()
                            .into_iter()
                            .map(|iid| crate::OpData::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn overclock_and_digivolve_data() {
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "パペット型"
        }));
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play] (effect index 0): playing Cendrillmon and opting in creates 1 [Familiar] token.
    #[test]
    fn on_play_plays_one_familiar() {
        let reg = Registry::new(vec![&CARD, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT22-040".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        let tokens = e.committed().players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
            .count();
        assert_eq!(tokens, 1, "1 [Familiar] token was played by [On Play]");
    }

    // [When Digivolving]: digivolving a Lv.5 into Cendrillmon and opting in creates 1 [Familiar] token.
    #[test]
    fn when_digivolving_plays_one_familiar() {
        let reg = Registry::new(vec![&CARD, &LV5, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-L5"])];
        g.players[0].hand = vec!["BT22-040".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let tokens = e.committed().players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
            .count();
        assert_eq!(
            tokens, 1,
            "1 [Familiar] token was played by the [When Digivolving]"
        );
    }

    // [All Turns][OPT]: when another of your Digimon is deleted, Cendrillmon may re-activate the
    // [When Digivolving] effect → another [Familiar] token.
    #[test]
    fn reactivates_on_other_ally_deleted() {
        let reg = Registry::new(vec![&CARD, &ALLY, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-040"])); // Cendrillmon
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // an ally that self-deletes
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the re-activation gate
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ally was deleted"
        );
        let tokens = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("BT22-Familiar-Token"))
            .count();
        assert_eq!(
            tokens, 1,
            "the re-activated [When Digivolving] played 1 [Familiar] token"
        );
    }
}
