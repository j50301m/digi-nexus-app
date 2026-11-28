//! BT6-030 Gabumon - Bond of Friendship（ガブモン-友情の絆-） — Blue Digimon, Lv.7, DP 14000, play cost 14, Mega,
//! [Unknown], Unknown.
//! Digivolve: Blue Lv.6: Cost 3.
//! Effect: [When Attacking][Once Per Turn] If you have a Tamer in play, you may unsuspend this
//!         Digimon.
//!         [When Attacking] Return 1 of your opponent's level 5 or lower Digimon to the bottom of
//!         its owner's deck. Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-14-1, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_030::UNSUSPEND_GATE;

use crate::decision::prompt::catalog::bt6_030::RETURN_PICK;

fn when_attacking_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have a Tamer in play" — a battle-area Tamer of the controller.
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

fn when_attacking_return(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-030",
    name: "ガブモン-友情の絆-",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(6),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNKNOWN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have a Tamer in play, you may unsuspend this Digimon.",
                "【アタック時】［ターンに1回］自分のテイマーがいるとき、このデジモンをアクティブにできる。",
                "【攻擊時】［每回合1次］場上存在我方馴獸師時，此數碼寶貝可置為活動狀態。",
                "【攻击时】[每回合1次]当我方的场上存在驯兽师时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Return 1 of your opponent's level 5 or lower Digimon to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
                "【アタック時】Lv.5以下の相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【攻擊時】將對方1隻Lv.5以下的數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
                "【攻击时】将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。丢弃该数码宝贝的所有进化源。",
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
                run: |ctx| when_attacking_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weak suspended decoy: the legal §11-2-7-1 player-or-Digimon target so the attack proceeds.
    static DECOY: CardDef = CardDef {
        number: "T-DECOY",
        name: "Decoymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: with a Tamer in play, opt to unsuspend; then return a chosen opponent Lv.≤5
    // Digimon (the bystander iid 12) to deck bottom, trashing its digivolution cards. The attack hits
    // a SEPARATE suspended decoy (iid 5) so the bystander survives to be inspected.
    #[test]
    fn when_attacking_unsuspends_and_returns_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP5, &UNDER, &DECOY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Attacker Gabumon - Bond. §11-2-5 requires an UNSUSPENDED attacker to declare; the §11-2
        // declaration then suspends it, and effect[0]'s "you may unsuspend" un-suspends it again —
        // so the unsuspend is observable (suspended after declaration → unsuspended by the effect).
        g.players[0].battle.push(inst(1, &["BT6-030"], false));
        g.players[0].battle.push(inst(2, &["T-TMR"], false)); // a Tamer in play
        g.players[1].battle.push(inst(5, &["T-DECOY"], true)); // attack target (suspended)
        g.players[1]
            .battle
            .push(inst(12, &["T-UNDER", "T-OPP5"], false)); // return target (bystander)
        g.players[1].deck = vec!["T-OPP5".into()]; // existing deck (bottom = index 0)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![12])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the unsuspend gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Unsuspended (the declaration suspended it; effect[0]'s "you may unsuspend" un-suspended it).
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(!attacker.suspended);
        // The return target left the field (returned to deck bottom).
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 12),
            "returned to deck"
        );
        // §4-7-8: its under-card (T-UNDER) was trashed (the slain decoy's T-DECOY is also in the
        // trash from the §14 battle — assert the under-card specifically, not the whole vector).
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UNDER".to_string()),
            "under-card trashed"
        );
        // The returned top went to the bottom of the deck (index 0).
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP5")
        );
    }
}
