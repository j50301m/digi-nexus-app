//! ST8-09 Slayerdramon（スレイヤードラモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Dragonkin].
//! Digivolve: cost 3 from a Lv.5 Blue.
//! Effect: [When Digivolving] This Digimon gains ＜Security Attack +1＞ for the turn. (This
//!         Digimon checks 1 additional security card.)
//!         [Your Turn] This Digimon is unblockable.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving_grant_sec_attack(ctx: &Ctx) -> RunResult {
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
    number: "ST8-09",
    name: "スレイヤードラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
            "[When Digivolving] This Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
            "【進化時】このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【進化時】此回合內，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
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
            run: |ctx| when_digivolving_grant_sec_attack(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Your Turn] This Digimon is unblockable.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unblockable)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The unblockable gate: Slayerdramon (attacker, your turn) can't be blocked even though the
    /// opponent has an eligible `<Blocker>` — no block decision is raised. (Reverting the sim.rs
    /// §12-1-1 gate would make this pause `AwaitDecision` instead.)
    #[test]
    fn unblockable_attacker_gets_no_block_decision() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-09"])); // unblockable attacker
        g.players[1].battle.push(stack_of(10, &["T-BLK"])); // eligible <Blocker>, unsuspended
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle // no block timing — proceeds straight to security check
        );
        let c = e.committed();
        let blk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("blocker stays");
        assert!(!blk.suspended); // never got to block (would have suspended as block cost)
        assert_eq!(c.players[1].security.len(), 0); // the one security card was checked
    }

    /// Contrast: a NON-unblockable attacker on the same board IS offered the block — proving the
    /// gate keys on the attacker's own restriction, not a blanket disable.
    #[test]
    fn non_unblockable_attacker_is_still_blockable() {
        let reg = Registry::new(vec![&CARD, &VANILLA, &BLOCKER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(2, &["T-VAN"])); // vanilla attacker (not unblockable)
        g.players[1].battle.push(stack_of(10, &["T-BLK"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision // block timing offered to p1
        );
    }

    /// `[Your Turn]` scope: the unblockable restriction is present on your turn and absent on
    /// the opponent's.
    #[test]
    fn unblockable_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST8-09"]));
        g.turn = 0;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
    }

    #[test]
    fn when_digivolving_grants_security_attack_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 digivolve
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // Lv.5 base
        g.players[0].hand = vec!["ST8-09".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
