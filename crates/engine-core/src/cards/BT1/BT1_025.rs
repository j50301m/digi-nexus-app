//! BT1-025 WarGreymon（ウォーグレイモン） — Red Lv.6 Digimon, DP 11000, play cost 12, Mega, [Dragonkin], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Red.
//! Effect: [When Digivolving] This Digimon gains ＜Security Attack +1＞ (This Digimon checks 1
//!         additional security card) for the turn. [Your Turn] This Digimon doesn't activate
//!         [Security] skills on Option Cards it checks.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-025",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGONKIN],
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
            "[When Digivolving] This Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【進化時】このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【進化時】此回合內，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【进化时】本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 red base for WarGreymon (Lv.5 Red, cost 3) to digivolve from.
    static BASE: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // A Lv.7 that only a Lv.6 may digivolve into.
    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // The file said Lv.5 while the card prints Lv.6, so anything reading this Digimon's level —
    // "level 6 or lower" targeting, a from-Lv.6 requirement — answered wrong about it. Set
    // `level` back to `Some(5)` to fail.
    #[test]
    fn wargreymon_is_a_level_6_source() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, "BT1-025"));
        g.players[0].hand = vec!["T-L7".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 bonus draw source
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            "a from-Lv.6 requirement accepts WarGreymon"
        );
    }

    #[test]
    fn when_digivolving_grants_self_security_attack() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].battle.push(on_field(1, "T-R5"));
        g.players[0].hand = vec!["BT1-025".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 bonus draw has a card to take
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let inst = &e.committed().players[0].battle[0];
        assert!(
            inst.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1))))
        );
    }

    #[test]
    fn suppresses_checked_option_security_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(on_field(1, "BT1-025"));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
        g.turn = 1; // opponent's turn
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
        );
    }
}
