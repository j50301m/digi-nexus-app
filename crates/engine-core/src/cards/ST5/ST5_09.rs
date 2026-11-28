//! ST5-09 MetalGreymon（メタルグレイモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Cyborg], Virus.
//! Digivolve: cost 3 from a Lv.4 Black.
//! Effect: [When Digivolving] Until the end of your opponent's next turn, 1 of your Digimon
//!   gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to
//!   force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]` grants ＜Blocker＞ (§16-5) to one chosen friendly Digimon for the A3
//! "until the end of your opponent's next turn" window (`Op::GrantKeyword` +
//! `Duration::UntilEndOfOpponentsNextTurn`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_09::BLOCKER_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST5-09",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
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
            "[When Digivolving] Until the end of your opponent's next turn, 1 of your Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
            "【進化時】次の相手のターン終了時まで、自分のデジモン1体は≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
            "【進化時】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
            "【进化时】直到下个对方的回合结束时为止，我方的1只数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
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
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::GrantKeyword {
                            targets: vec![iid],
                            keyword: Kw::Blocker,
                            duration: Duration::UntilEndOfOpponentsNextTurn,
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

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_digivolving_grants_blocker_to_a_chosen_digimon() {
        let reg = Registry::new(vec![&CARD, &LV4, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-LV4")); // digivolve source
        g.players[0].battle.push(on_field(2, "T-OTH")); // the grant target
        g.players[0].hand.push("ST5-09".into());
        let mut e = Engine::new(g, &reg);
        // digivolve MetalGreymon onto iid 1; [When Digivolving] then asks which Digimon.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // grant <Blocker> to OTHER
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 2, Property::Blocker)); // OTHER now blocks
        assert!(!crate::has_keyword(c, &reg, 1, Property::Blocker)); // MetalGreymon did not
    }

    #[test]
    fn forced_self_grant_when_sole_digimon() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-LV4"));
        g.players[0].hand.push("ST5-09".into());
        let mut e = Engine::new(g, &reg);
        // MetalGreymon is the only friendly Digimon after digivolving ⇒ forced self-target.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // forced self-grant
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Blocker
        ));
    }
}
