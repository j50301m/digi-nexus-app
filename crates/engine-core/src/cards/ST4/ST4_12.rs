//! ST4-12 Rosemon（ロゼモン） — Green Digimon, Lv.6, DP 11000, play cost 10, Mega, [Fairy], Data.
//! Digivolve: cost 3 from a Lv.5 Green.
//! Effect: [When Digivolving] 1 of your opponent's Digimon can't attack or block until the
//!         end of their next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §11-1-2, §12-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_12::RESTRICT_PICK;

fn rosemon(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .flat_map(|iid| {
                [
                    Op::Restrict {
                        iid: iid.clone(),
                        restriction: Restriction::Attack,
                        duration: Duration::UntilEndOfOpponentsNextTurn,
                    },
                    Op::Restrict {
                        iid,
                        restriction: Restriction::Block,
                        duration: Duration::UntilEndOfOpponentsNextTurn,
                    },
                ]
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST4-12",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Mega,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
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
    traits: &[crate::TypeTrait::FAIRY],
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
            "[When Digivolving] 1 of your opponent's Digimon can't attack or block until the end of their next turn.",
            "【進化時】次の相手のターン終了時まで、相手のデジモン1体はアタックとブロックができない。",
            "【進化時】在下一個對方回合結束前，對方1隻數碼寶貝無法攻擊和格擋。",
            "【进化时】直到下个对方的回合结束时为止，对方的1只数码宝贝无法进行攻击和阻挡。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| rosemon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn has_restrict(inst: &Instance, r: Restriction) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Restrict(x) if x == r))
    }

    #[test]
    fn digivolving_restricts_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 digivolve
        g.players[0].battle.push(on_field(1, "T-BASE")); // Lv.5 green base
        g.players[0].hand = vec!["ST4-12".into()];
        g.players[1].battle.push(on_field(10, "T-OPP")); // sole opponent ⇒ forced target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced restrict target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target present");
        assert!(has_restrict(opp, Restriction::Attack)); // can't attack
        assert!(has_restrict(opp, Restriction::Block)); // can't block
    }
}
