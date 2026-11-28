//! BT5-035 Starmons（スターモンズ） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Major], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] For each Digimon you have in play, 1 of your opponent's Digimon gets -1000 DP
//!         for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Play]: pick 1 opponent Digimon, reduce its DP by 1000 × (count of YOUR Digimon in play). The
//! count INCLUDES Starmons itself (Q1317 — it is on the field during its own [On Play]); only ONE
//! target (Q1318 — the magnitude scales, not the number of targets); the value is fixed at
//! resolution (Q1319). Single `Op::ModifyDp` with a computed delta.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_035::PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let count = ctx.all_digimons(Filter::your_digimon()).len() as i32;
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -1000 * count,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-035",
    name: "スターモンズ",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAJOR],
    effect_texts: &[EffectText {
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
            "[On Play] For each Digimon you have in play, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【登場時】このターンの間、自分のデジモン1体ごとに、相手のデジモン1体のDPを-1000する。",
            "【登場時】此回合內，我方每有1隻數碼寶貝，對方1隻數碼寶貝的DP值-1000。",
            "【登场时】本回合中，我方的场上每存在1只数码宝贝，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Two of your Digimon (Starmons itself + 1 ally) → -2000 DP on the chosen opponent Digimon.
    #[test]
    fn dp_scales_with_your_digimon_count_incl_self() {
        let reg = Registry::new(vec![&CARD, &OPP, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(on_field(2, "T-ALLY"));
        g.players[1].battle.push(on_field(5, "T-OPP"));
        g.players[0].hand = vec!["BT5-035".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![5]));
        }
        assert_eq!(r, StepResult::Idle);
        // Starmons (iid fresh) + ally = 2 your Digimon → -2000; 5000 − 2000 = 3000.
        assert_eq!(crate::effective_dp(e.committed(), &reg, 5), 3000);
    }
}
