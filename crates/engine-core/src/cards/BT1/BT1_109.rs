//! BT1-109 Smashed Potatoes（スマッシュポテト） — Green Option, play cost 2.
//! Effect: [Main] For the turn, the next time you would digivolve one of your green Digimon
//!         from level 5 to level 6, decrease the digivolution cost by 4.
//! Inherited: (none)
//! Security: (none)
//!
//! G (conditional one-shot digivolve discount): sets
//! `Game::next_digivolve_discount_cond` to a `DigivolveDiscountCond` matched in
//! `digivolve_costs` only against a green source-top, source level 5, target level 6 — and
//! consumed by the next MATCHING digivolve (reset at turn end). A non-matching digivolve is
//! neither discounted nor consumes it.

use crate::cards::prelude::*;

fn main_set_discount(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::SetNextDigivolveDiscountConditional {
            player: ctx.controller,
            cond: DigivolveDiscountCond {
                color: Some(Color::Green),
                from_level: Some(5),
                to_level: Some(6),
                to_traits: Vec::new(),
                delta: 4,
                return_at_eot: false, // BT1-109 is the plain G discount — no deferred return
            },
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-109",
    name: "スマッシュポテト",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[EffectText {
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
            "[Main] For the turn, the next time you would digivolve one of your green Digimon from level 5 to level 6, decrease the digivolution cost by 4.",
            "【メイン】このターンの間、次に緑の自分のデジモンがLv.5からLv.6に進化するときに支払う進化コストを-4する。",
            "【主要】此回合內，我方的綠色數碼寶貝從Lv.5進化到Lv.6時，耗費進化消耗值-4。",
            "【主要】本回合中，当下次我方的绿色数码宝贝从Lv.5进化至Lv.6时需支付的进化费用-4。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_set_discount(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GDIGI: CardDef = CardDef {
        number: "T-GDG",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A green Lv.6 Mega digivolving from a green Lv.5, base cost 4 → discounted to 0.
    static MEGA: CardDef = CardDef {
        number: "T-MEGA",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] sets the conditional discount; a green Lv.5→6 digivolve then costs 4 less and
    // consumes it. (Revert the discount apply in digivolve_costs → the cost stays 4.)
    #[test]
    fn green_5_to_6_digivolve_costs_4_less() {
        let reg = Registry::new(vec![&CARD, &GDIGI, &MEGA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // after the cost-2 Option, memory stays at 1 (p0's side) so the turn doesn't end
        g.players[0].hand = vec!["BT1-109".into(), "T-MEGA".into()];
        g.players[0].battle.push(on_field(1, "T-GDG")); // §4-22 green source + digivolve target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.next_digivolve_discount_cond,
            Some(DigivolveDiscountCond {
                color: Some(Color::Green),
                from_level: Some(5),
                to_level: Some(6),
                to_traits: Vec::new(),
                delta: 4,
                return_at_eot: false,
            }),
            "the conditional discount is set"
        );
        // Now digivolve Greenmon (Lv.5 green) into the Mega (base cost 4) — discounted to 0.
        // Memory sits at 1 (3 - the cost-2 Option); digivolving for 0 leaves it unchanged.
        let mem_before = c.memory;
        let mut e2 = Engine::new(c.clone(), &reg);
        assert_eq!(
            e2.act(Action::Digivolve {
                player: 0,
                hand_idx: 0, // T-MEGA is now hand index 0 (Smashed Potatoes left the hand)
                target: 1,
            }),
            StepResult::Idle
        );
        let c2 = e2.committed();
        assert_eq!(c2.memory, mem_before, "digivolve cost 4 - 4 = 0 paid");
        assert_eq!(
            c2.players[0].battle[0].stack_top().map(|s| s.as_str()),
            Some("T-MEGA")
        );
        assert_eq!(
            c2.next_digivolve_discount_cond, None,
            "consumed by the matching digivolve"
        );
    }
}
