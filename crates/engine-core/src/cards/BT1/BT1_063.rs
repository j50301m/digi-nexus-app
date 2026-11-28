//! BT1-063 Seraphimon（セラフィモン） — Yellow Lv.6 Digimon, DP 10000, play cost 12, Mega, [Seraph]/[Three Great
//! Angels], Vaccine.
//! Digivolve: Lv.5 Yellow: Cost 3.
//! Effect: [When Digivolving] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on
//!         top of your security stack.)
//!         [Your Turn] While you have 3 or more security cards, this Digimon gains ＜Security
//!         Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-063",
    name: "セラフィモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[
        crate::TypeTrait::SERAPH,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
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
            "[When Digivolving] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【進化時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
            "【進化時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【进化时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
        // [Your Turn] While you have 3+ security cards, this Digimon gains <Security Attack +1>.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                let sec = pctx.game.security_len(pctx.controller);
                sec >= 3
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_recovers_one() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].hand = vec!["BT1-063".into()];
        g.players[0].deck = vec!["T-OPT".into(), "T-OPT".into()]; // 1 for §8-1-3 draw, 1 for recovery
        g.players[0].security = vec!["T-OPT".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 3); // 2 + 1 recovered
    }

    #[test]
    fn security_attack_plus_one_when_three_or_more_security() {
        // p0 attacks the player with Seraphimon; with 3 security it checks 1 + 1 = 2.
        let reg = Registry::new(vec![&CARD, &BASE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut sera = stack_of(1, &["T-Y5", "BT1-063"]);
        sera.suspended = false;
        sera.entered_turn = 0;
        g.players[0].battle.push(sera);
        g.players[0].security = vec!["T-OPT".into(); 3]; // own security ⇒ keyword live
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 0); // both checked (count 2)
    }
}
