//! BT14-052 Panjyamon（パンジャモン） — Digimon / Green / Lv.5 / DP 7000 / play 8 / digivolve Green 3 from Lv.4
//! Traits: Beastkin · Form Ultimate · Attribute Vaccine
//! [Effect]
//!   ＜Piercing＞
//!   [When Digivolving] Suspend 1 of your opponent's Digimon.
//!   (Rule) Name: Treated as having [Leomon].
//! [Inherited] [Your Turn] While this Digimon has [Leomon] in its name, it gets +2000 DP.
//! [Security] (none)
//! Q&A: Q2420/Q2421 — the "(Rule) Name: Treated as having [Leomon]" is a RULE not an effect: the card
//!   counts as having [Leomon] IN ITS NAME (the CONTAINS form) in every zone, but is NOT treated as
//!   exactly [Leomon] (§2-3-4-4).

use crate::card_query::catalog::bt14_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_052::SUSPEND_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[Your Turn]` +2000 DP while the carrier (`self_iid`) has [Leomon] in its name.
fn inherited_leomon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-052",
    name: "パンジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::BEASTKIN],
    also_having: &["レオモン"], // (Rule) Name: Treated as having [Leomon] (CONTAINS form, Q2420/21)
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体をレストさせる。",
            "【進化時】使對方1隻數碼寶貝休息。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_leomon_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A carrier whose name CONTAINS [Leomon] (for the inherited +2000 check).
    static LEOMON_TOP: CardDef = CardDef {
        number: "T-LEO",
        name: "サーベルレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn name_alias_leomon_and_piercing() {
        assert!(
            crate::test_name_contains(&CARD, "レオモン"),
            "treated as having [Leomon] in name"
        );
        // §2-3-4-4 / Q2420-21: contains-only — never a card WITH THE NAME [Leomon].
        assert!(CARD.also_having.contains(&"レオモン") && !crate::test_name_is(&CARD, "レオモン"));
        assert!(CARD.properties.contains(&Property::Piercing));
    }

    // [When Digivolving]: suspend 1 opponent Digimon.
    #[test]
    fn when_digivolving_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-052".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended, "the opponent Digimon was suspended");
    }

    // Inherited +2000 fires only while the carrier top has [Leomon] in its name, on YOUR turn.
    #[test]
    fn inherited_plus_2000_while_carrier_is_leomon() {
        let reg = Registry::new(vec![&CARD, &LEOMON_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Panjyamon buried under a [Leomon]-name top → +2000.
        g.players[0].battle.push(inst(1, &["BT14-052", "T-LEO"]));
        // Panjyamon buried under a plain top → no bonus.
        g.players[0].battle.push(inst(2, &["BT14-052", "T-PLAIN"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "12000 + 2000 (Leomon carrier)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 11000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            11000,
            "plain carrier, no bonus"
        );
    }
}
