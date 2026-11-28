//! BT4-061 BanchoLeomon（バンチョーレオモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Mega, [Beastkin]/[Boss], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Green.
//! Effect: [On Deletion] Suspend up to 2 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion, ActiveAt::Top`): a "suspend up to 2" mass pick — the
//! "up to N" mass-select is only LABELED, never gated (decision-UX rule), with `min = 0` so the
//! controller may pick fewer / none. No candidates ⇒ the pick is skipped. Each picked opponent
//! Digimon is suspended (`Op::Suspend`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_061::SUSPEND_PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 2, &SUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Suspend { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-061",
    name: "バンチョーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::BOSS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Suspend up to 2 of your opponent's Digimon.",
            "【消滅時】相手のデジモン2体までをレストさせる。",
            "【消滅時】使對方至多2隻數碼寶貝休息。",
            "【消灭时】将对方的最多2只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // BanchoLeomon (11000) attacks a suspended 13000 → loses the battle → deleted → [On Deletion]
    // suspends up to 2 opponent Digimon.
    #[test]
    fn on_deletion_suspends_two_opponents() {
        let reg = Registry::new(vec![&CARD, &BIG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT4-061"], false)); // attacker (will die)
        g.players[1].battle.push(stack_of(10, &["T-BIG"], true)); // 13000 suspended → BanchoLeomon dies
        g.players[1].battle.push(stack_of(11, &["T-FOE"], false));
        g.players[1].battle.push(stack_of(12, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![11, 12])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // BanchoLeomon deleted
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 12)
                .unwrap()
                .suspended
        );
    }
}
