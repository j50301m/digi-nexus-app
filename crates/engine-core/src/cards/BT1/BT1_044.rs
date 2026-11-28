//! BT1-044 MetalGarurumon（メタルガルルモン） — Blue Lv.6 Digimon, DP 11000, play cost 12, Mega, [Cyborg], Data.
//! Digivolve: cost 3 from a Lv.5 Blue.
//! Effect: [When Attacking] Play 1 level 4 or lower digivolution card under this card as another
//!         Digimon without paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_044::PLAY_UNDER_PROMPT;

fn when_attacking_play_under(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Candidate digivolution cards: under the top, Digimon-typed, level <= 4.
    let mut cands: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4) {
            cands.push(pos);
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let locations: Vec<_> = cands
        .iter()
        .map(|&position| (me.clone(), position))
        .collect();
    let Some(selected) = ctx
        .for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_UNDER_PROMPT),
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
        card: selected,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-044",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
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
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Play 1 level 4 or lower digivolution card under this card as another Digimon without paying its memory cost.",
            "【アタック時】このデジモンの進化元のLv.4以下のデジモンカード1枚を、コストを支払わずに別のデジモンとして登場させる。",
            "【攻擊時】此數碼寶貝1張Lv.4以下的進化元數碼寶貝卡，不耗費消耗值並作為新的數碼寶貝登場。",
            "【攻击时】选择此数码宝贝的进化源中1张等级不高于Lv.4的数码宝贝卡牌，不支付费用将其作为另1只数码宝贝登场",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_play_under(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 under-card eligible to be replayed.
    static UNDER4: CardDef = CardDef {
        number: "T-UNDER4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 under-card — NOT eligible (level > 4).
    static UNDER5: CardDef = CardDef {
        number: "T-UNDER5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn when_attacking_plays_a_lv4_under_card_for_free() {
        let reg = Registry::new(vec![&CARD, &UNDER4, &UNDER5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // MetalGarurumon over [UNDER5, UNDER4] — only the Lv.4 is eligible.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-UNDER5", "T-UNDER4", "BT1-044"], false));
        let mut foe = stack_of(2, &["T-FOE"], true);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // Only the Lv.4 under-card is offered (index 0 in the candidate list).
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Lv.4 became its own Digimon; the host kept its top + the Lv.5 under-card.
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(host.stack(), vec!["T-UNDER5", "BT1-044"]);
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-UNDER4".to_string()])
            .expect("Lv.4 under-card replayed as a new Digimon");
        assert!(played.played_this_turn); // §7-1-2-1 summoning sickness
    }

    #[test]
    fn no_eligible_under_card_is_a_noop() {
        // Only a Lv.5 under-card → nothing eligible → no decision, the attack proceeds.
        let reg = Registry::new(vec![&CARD, &UNDER5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-UNDER5", "BT1-044"], false));
        let mut foe = stack_of(2, &["T-FOE"], true);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        // Host stack untouched (no under-card replayed).
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(host.stack(), vec!["T-UNDER5", "BT1-044"]);
    }
}
