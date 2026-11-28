//! BT1-061 Mistymon（ミスティモン） — Yellow Lv.5 Digimon, DP 7000, play cost 7, Ultimate, [Magic Warrior], Virus.
//! Digivolve: Lv.4 Yellow: Cost 3.
//! Effect: [On Play] 2 of your opponent's Digimon get -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! "2 of your opponent's Digimon" = pick exactly 2 (auto-resolves to all when fewer than 2
//! exist — `pick_digimons_prompt` forces when it can't reach `min`). Each chosen target gets
//! -3000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_061::DEBUFF_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 2, 2, &DEBUFF_PROMPT)?;
    Ok(Outcome::Sequence(
        Simultaneous::ModifyDp {
            targets,
            delta: -3000,
            duration: Duration::ThisTurn,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-061",
    name: "ミスティモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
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
    traits: &[crate::TypeTrait::MAGIC_WARRIOR],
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
            "[On Play] 2 of your opponent's Digimon get -3000 DP for the turn.",
            "【登場時】このターンの間、相手のデジモン2体のDPを-3000する。",
            "【登場時】此回合內，對方2隻數碼寶貝的DP值-3000。",
            "【登场时】本回合中，对方2只数码宝贝的DP-3000。",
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

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_debuffs_two_chosen_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-061".into()];
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].battle.push(stack_of(11, &["T-FOE"]));
        g.players[1].battle.push(stack_of(12, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        assert_eq!(effective_dp(e.committed(), &reg, 10), 2000); // 5000 - 3000
        assert_eq!(effective_dp(e.committed(), &reg, 11), 2000);
        assert_eq!(effective_dp(e.committed(), &reg, 12), 5000); // untouched
    }

    #[test]
    fn auto_resolves_when_only_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-061".into()];
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // Only 1 target (< min 2) ⇒ forced, no pause.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(effective_dp(e.committed(), &reg, 10), 2000);
    }
}
