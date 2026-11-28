//! ST1-08 Garudamon（ガルダモン） — Red Digimon, Lv.5, DP 7000, play cost 6, [Birdkin].
//! Effect: [When Digivolving] 1 of your Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]` (§8-1-2-4) fires the `Event::Digivolved` self-trigger; the
//! controller chooses 1 of their Digimon (may be itself) to gain +3000 DP until end of
//! turn (§15-12, `Duration::ThisTurn`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st1_08::BUFF_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST1-08",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::BIRDKIN],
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
            "[When Digivolving] 1 of your Digimon gets +3000 DP for the turn.",
            "【進化時】このターンの間、自分のデジモン1体のDPを+3000する。",
            "【進化時】此回合內，我方1隻數碼寶貝的DP值+3000。",
            "【进化时】本回合中，我方1只数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PROMPT)?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::ModifyDp {
                            iid,
                            delta: 3000,
                            duration: Duration::ThisTurn,
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red base to digivolve Garudamon from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_digivolving_grants_plus_3000() {
        // Digivolve Garudamon onto the Lv.4 base ⇒ [When Digivolving] grants +3000 to
        // the only legal target (itself), recorded as a ThisTurn DP buff.
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // economy-safe: keep memory on p0's side so the turn doesn't end
        g.players[0].battle.push(on_field(1, "T-BASE"));
        g.players[0].hand = vec!["ST1-08".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Only legal target is Garudamon itself (iid 1).
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let inst = &e.committed().players[0].battle[0];
        assert_eq!(
            inst.stack(),
            vec!["T-BASE".to_string(), "ST1-08".to_string()]
        );
        assert!(
            inst.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(3000))
                    && b.duration == crate::DurationData::ThisTurn)
        );
    }
}
