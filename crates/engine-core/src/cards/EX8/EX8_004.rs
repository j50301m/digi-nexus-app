//! EX8-004 Motimon（モチモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser]/[NSp].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn] [Once Per Turn] When any of your other [NSp] trait Digimon are played, if
//!            this Digimon has the [NSp] trait, this Digimon may attack.
//! Security: (none)
//!
//! References: §11-2.

use crate::cards::prelude::*;

/// The carrier's top card has the [NSp] trait ("if this Digimon has the [NSp] trait").
fn carrier_has_nsp(ctx: &Ctx, me: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::ex8_004::TRAIT_EXACT_1.matches(&d))
}

/// `[Your Turn][Once Per Turn]`: when another of your [NSp] Digimon is played and the carrier has
/// [NSp], the carrier may attack.
fn on_nsp_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "your OTHER [NSp] trait Digimon" — yours, not the carrier itself, with [NSp].
        if *player != ctx.controller || *iid == me {
            return false;
        }
        if top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_none_or(|d| !crate::card_query::catalog::ex8_004::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }
        true
    })
}

fn on_nsp_played(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has the [NSp] trait" — the carrier over Motimon.
    if !carrier_has_nsp(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-004",
    name: "モチモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your other [NSp] trait Digimon are played, if this Digimon has the [NSp] trait, this Digimon may attack.",
            "【自分のターン】[ターンに1回]特徴に「NSp」を持つ他の自分のデジモンが登場したとき、このデジモンが特徴に「NSp」を持つなら、このデジモンでアタックできる。",
            "【我方回合】［每回合1次］我方其他擁有「NSp」特徵的數碼寶貝登場時，若此數碼寶貝擁有「NSp」特徵，可使用此數碼寶貝進行攻擊。",
            "【我方的回合】[每回合1次]当我方其它拥有“NSp”特征的数码宝贝登场时，若此数码宝贝拥有“NSp”特征，则可以用此数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_nsp_played_trigger)),
            run: |ctx| on_nsp_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier over Motimon — an [NSp] Lv.3 Digimon (so "this Digimon has [NSp]" holds).
    static NSP_HOST: CardDef = CardDef {
        number: "T-NSPH",
        name: "NspHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [NSp] (the gate "if this Digimon has [NSp]" fails).
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLH",
        name: "PlainHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The [NSp] Digimon whose play triggers the effect.
    static NSP_PLAY: CardDef = CardDef {
        number: "T-NSPP",
        name: "NspPlaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // A non-[NSp] Digimon whose play does NOT trigger.
    static PLAIN_PLAY: CardDef = CardDef {
        number: "T-PLP",
        name: "PlainPlaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    // Playing another [NSp] Digimon during your turn offers the carrier an optional attack, which
    // deletes the opponent's security when accepted. Revert-sensitive: without the body no attack is
    // granted, so security stays.
    #[test]
    fn nsp_play_grants_carrier_optional_attack() {
        let reg = Registry::new(vec![&CARD, &NSP_HOST, &NSP_PLAY]);
        let mut g = base_game();
        // The carrier (Motimon under an [NSp] Lv.3), entered earlier so it can attack the player.
        let mut carrier = inst(1, &["EX8-004", "T-NSPH"]);
        carrier.entered_turn = 0;
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-NSPP".into()]; // an [NSp] Digimon to play
        g.players[1].security = vec!["T-NSPP".into()]; // 1 security → the attack removes it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The optional granted attack (scope Any) is a mode offer [decline, player, …];
                // mode 1 = attack the player directly (removes 1 security).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the granted attack hit the player and removed security"
        );
    }

    // If the carrier does NOT have [NSp], the "if this Digimon has [NSp]" gate fails → no attack
    // granted (revert-proof gate). The opponent's security is untouched.
    #[test]
    fn no_grant_when_carrier_lacks_nsp() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &NSP_PLAY]);
        let mut g = base_game();
        let mut carrier = inst(1, &["EX8-004", "T-PLH"]);
        carrier.entered_turn = 0;
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-NSPP".into()];
        g.players[1].security = vec!["T-NSPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_attack_offer = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    saw_attack_offer = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !saw_attack_offer,
            "the failed carrier-trait gate offered no attack"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "carrier without [NSp] → no attack granted, security intact"
        );
    }

    // Playing a non-[NSp] Digimon does not trigger, even with an [NSp] carrier (revert-proof: the
    // played card's trait matters).
    #[test]
    fn no_grant_when_played_lacks_nsp() {
        let reg = Registry::new(vec![&CARD, &NSP_HOST, &PLAIN_PLAY]);
        let mut g = base_game();
        let mut carrier = inst(1, &["EX8-004", "T-NSPH"]);
        carrier.entered_turn = 0;
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-PLP".into()]; // a non-[NSp] Digimon
        g.players[1].security = vec!["T-PLP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_attack_offer = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    saw_attack_offer = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !saw_attack_offer,
            "the failed played-card trait gate offered no attack"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the played Digimon lacks [NSp] → no attack granted"
        );
    }
}
