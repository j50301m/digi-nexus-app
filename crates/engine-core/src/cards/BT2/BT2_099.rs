//! BT2-099 Glorious Burst（グロリアスバースト） — Yellow Option, play cost 9.
//! Effect: Reduce the memory cost of this card in your hand by 1 for each yellow Tamer you have
//!         in play.
//!         [Main] 1 of your opponent's Digimon gets -12000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! Q1501/Q3307: each yellow Tamer changes the card's current cost in hand.
//! - effect[0] `[Main]`: a labeled mandatory pick of 1 opponent Digimon → `Op::ModifyDp{-12000,
//!   ThisTurn}`. No `[Security]` box (the oracle has none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_099::DEBUFF_PICK;

/// One memory off per yellow Tamer the controller has in play (the §7-1-3 reduction).
/// `Filter` is Digimon-only, so a Tamer is counted directly off the controller's battle area.
fn yellow_tamer_discount(pctx: &PersistentCtx) -> i32 {
    pctx.game
        .battle(pctx.controller)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .count() as i32
}

fn main_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -12000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-099",
    name: "グロリアスバースト",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(9),
    option_cost: Some(OptionCost::Hand(|ctx| {
        9_i32.saturating_sub(yellow_tamer_discount(ctx))
    })),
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
            "[Main] 1 of your opponent's Digimon gets -12000 DP for the turn.",
            "【メイン】このターンの間、相手のデジモン1体のDPを-12000する。",
            "【主要】此回合內，對方1隻數碼寶貝的DP值-12000。",
            "【主要】本回合中，对方1只数码宝贝的DP-12000。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_debuff(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Cost reduction: 2 yellow Tamers ⇒ play cost 9 − 2 = 7. [Main] debuffs a chosen opponent
    // by -12000 (13000 → 1000).
    #[test]
    fn cost_reduced_per_yellow_tamer_then_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC, &YTAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7; // exactly the reduced cost (9 − 2)
        g.players[0].hand = vec!["BT2-099".into()];
        g.players[0].battle.push(on_field(1, "T-SRC")); // §4-22 yellow source
        g.players[0].battle.push(on_field(2, "T-YTMR")); // yellow Tamer
        g.players[0].battle.push(on_field(3, "T-YTMR")); // yellow Tamer
        g.players[1].battle.push(on_field(10, "T-OPP")); // 13000 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 0, "paid 7 (9 − 2 Tamers) from 7");
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "13000 − 12000");
    }

    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "each yellow Tamer you have in play" counts CURRENT colour — a
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) discounts 1. With
    // memory exactly 8 the option is affordable ONLY if that Tamer counts. (The printed read
    // counted 0 and refused the play.)
    #[test]
    fn cost_reduced_by_a_tamer_that_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &SRC, &RTAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8; // exactly 9 − 1
        g.players[0].hand = vec!["BT2-099".into()];
        g.players[0].battle.push(on_field(1, "T-SRC"));
        let mut tamer = on_field(2, "T-RTMR"); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(on_field(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 0, "paid 8 (9 − 1 Tamer that is yellow NOW)");
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000);
    }

    // No yellow Tamers ⇒ the card's reduction yields 0, so the FULL cost 9 is paid (vs the
    // discounted-cost test). Memory starts at 9 so paying 9 lands on 0 — §6-6-4 postpones turn-end
    // at 0+, so the turn continues and the [Main] -12000 ThisTurn debuff is observable. (If we paid
    // into the opponent's side the turn would end and the ThisTurn buff would expire — that's why
    // this test keeps memory at 0, isolating "full cost, no discount" from turn-end interactions.)
    #[test]
    fn full_cost_without_yellow_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 9; // pays the full undiscounted 9 → 0 (still your side, turn continues)
        g.players[0].hand = vec!["BT2-099".into()];
        g.players[0].battle.push(on_field(1, "T-SRC")); // §4-22 yellow source (no Tamer ⇒ no discount)
        g.players[1].battle.push(on_field(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 0,
            "paid the full 9 (no Tamer discount) from 9 ⇒ 0"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "13000 − 12000 debuff applied"
        );
    }
}
