//! EX3-005 Vorvomon（ヴォーボモン） — digimon / red / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Rock Dragon].
//! Digivolve: colors red·black; cost 0; level 2.
//! Effect: 【自分のターン】［ターンに1回］自分の「栗原ヒナ」が登場したとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【アタック時】このデジモンが【登場時】効果を持つとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::card_query::catalog::ex3_005 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_005::DELETE_PICK;

/// Whether the active top prints an `[On Play]` heading, including a combined box.
pub fn has_on_play_effect(d: &impl CardFacts) -> bool {
    d.effects()
        .iter()
        .any(|e| e.when.includes_timing(When::OnPlay) && e.active_at == ActiveAt::Top)
}

/// Delete 1 opponent Digimon with ≤3000 effective DP (mandatory pick; nothing if no target).
fn delete_le_3000(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// Printed `[Your Turn][Once Per Turn]`: when you play [Hina Kurihara], delete 1 opp Digimon ≤3000.
fn when_hina_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false; // "When YOU play …" + [Your Turn]
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        {
            return false;
        }
        true
    })
}

fn when_hina_played(ctx: &Ctx) -> RunResult {
    delete_le_3000(ctx)
}

/// Inherited `[When Attacking]`: if the carrier has an [On Play] effect, delete 1 opp ≤3000.
/// Owned here; EX3-007 prints the identical inherited box and reuses this body.
pub fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.game.has_effect_timing(ctx.registry, &me, When::OnPlay) {
        return Ok(Outcome::Nothing);
    }
    delete_le_3000(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX3-005",
    name: "ヴォーボモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon has an [On Play] effect, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】このデジモンが【登場時】効果を持つとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】此數碼寶貝持有【登場時】效果時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】当此数码宝贝拥有【登场时】效果时，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play [Hina Kurihara], delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【自分のターン】［ターンに1回］自分の「栗原ヒナ」が登場したとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］我方的「栗原陽菜」登場時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【我方的回合】[每回合1次]当我方的“栗原阳菜”登场时，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(when_hina_played_trigger)),
                run: |ctx| when_hina_played(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Other Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Oppsmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A host WITH an [On Play] effect (so the inherited gate passes).
    static ONPLAY_HOST: CardDef = CardDef {
        number: "T-OPH",
        name: "OnPlayHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // A host WITHOUT an [On Play] effect.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLH",
        name: "PlainHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed [Your Turn]: playing [Hina Kurihara] deletes a ≤3000 opp Digimon (the 5000 is safe).
    #[test]
    fn playing_hina_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &HINA, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-005"]));
        g.players[0].hand = vec!["T-HINA".into()];
        g.players[1].battle.push(inst(10, &["T-OS"])); // 3000 → deletable
        g.players[1].battle.push(inst(11, &["T-OB"])); // 5000 → safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 opp is safe"
        );
    }

    // Playing a DIFFERENT Tamer does not trigger.
    #[test]
    fn playing_other_tamer_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-005"]));
        g.players[0].hand = vec!["T-OT".into()];
        g.players[1].battle.push(inst(10, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "not Hina → no delete"
        );
    }

    // Inherited [When Attacking]: a host WITH an [On Play] effect deletes a ≤3000 opp on attack.
    #[test]
    fn inherited_deletes_when_host_has_on_play() {
        let reg = Registry::new(vec![&CARD, &ONPLAY_HOST, &OPP_SMALL, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Attacker = OnPlayHost over an EX3-005 digivolution card (carries the inherited box).
        g.players[0].battle.push(inst(1, &["EX3-005", "T-OPH"]));
        g.players[1].battle.push(inst(10, &["T-OS"])); // 3000 → deletable
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "host has an [On Play] → the inherited delete fired"
        );
    }

    // Inherited negative: a host WITHOUT an [On Play] effect → no delete on attack.
    #[test]
    fn inherited_no_delete_when_host_lacks_on_play() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &OPP_SMALL, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-005", "T-PLH"]));
        g.players[1].battle.push(inst(10, &["T-OS"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "host lacks an [On Play] → no inherited delete"
        );
    }
}
