//! BT13-027 Shaujinmon（シャウジンモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / digivolve Blue 3 from Lv.4
//! Traits: Wizard · Form Ultimate · Attribute Virus
//! [Effect]
//!   ＜Blocker＞
//!   [Opponent's Turn] When an opponent's Digimon attacks, you may play 1 level 4 or lower Digimon
//!     card from this Digimon's digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_027::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_027::PLAY_PICK;

/// "level 4 or lower Digimon card" (read on a digivolution-card printed def).
fn le4_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && d.printed_level().matches(|l| l <= 4)
}

fn opp_attack_play_under(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Candidates: this Digimon's OWN under-cards (below the top) that are Lv.≤4 Digimon cards.
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let mut idxs: Vec<usize> = Vec::new();

    for (pos, d) in inst.under_cards(ctx.registry) {
        if le4_digimon(d) {
            idxs.push(pos);
        }
    }
    if idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = idxs
            .iter()
            .map(|&position| (me.clone(), position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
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
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-027",
    name: "シャウジンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When an opponent's Digimon attacks, you may play 1 level 4 or lower Digimon card from this Digimon's digivolution cards without paying the cost.",
            "【相手のターン】相手のデジモンがアタックしたとき、このデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【對方回合】對方的數碼寶貝攻擊時，從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【对方的回合】当对方的数码宝贝进行攻击时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| opp_attack_play_under(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER4: CardDef = CardDef {
        number: "T-U4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER5: CardDef = CardDef {
        number: "T-U5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-027"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [Opponent's Turn] opp Digimon attacks → play a Lv.≤4 under-card for free (the Lv.5 is ineligible).
    #[test]
    fn opp_attack_plays_le4_under_card() {
        let reg = Registry::new(vec![&CARD, &UNDER4, &UNDER5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Shaujinmon (p0) with a Lv.4 and a Lv.5 under-card.
        g.players[0]
            .battle
            .push(inst(1, &["T-U5", "T-U4", "BT13-027"]));
        g.players[1].battle.push(inst(30, &["T-ATK"])); // attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_options = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    saw_options = options.len();
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // After the under-card is played the attack continues; Shaujinmon's printed
                // ＜Blocker＞ offers an optional block (min 0). Decline it (empty) — this test
                // verifies the under-card play, not the block.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            saw_options, 1,
            "only the Lv.≤4 under-card is a candidate (the Lv.5 is excluded)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-U4")),
            "the Lv.4 under-card was played as a new Digimon"
        );
    }
}
