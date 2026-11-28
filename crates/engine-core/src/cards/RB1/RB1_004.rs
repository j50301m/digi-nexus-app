//! RB1-004 アグモン — Red Lv.3 Digimon; DP 2000; play cost 3; 成長期; ワクチン種; 爬虫類型.
//! Digivolve: Red Lv.2 for 0. Main/security: none.
//! Inherited: 【自分のターン】このデジモンが名称に「グレイモン」を含む間、このデジモンをDP+2000。
//! 〈ルール〉カードナンバー:「P-009」としても扱い、デッキに「P-009」とあわせて4枚まで入れられる。

use crate::card_query::catalog::rb1_004 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "RB1-004",
    also_card_numbers: &["P-009"],
    name: "アグモン",
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.this_instance()
                    .and_then(|instance| top_card_def(ctx.game, ctx.registry, instance.iid()))
                    .is_some_and(|card| card.matches_name(&query::GREYMON))
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inherited_bonus_requires_greymon_and_your_turn_and_applies_in_battle() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["RB1-004".into(), "ST1-07".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["RB1-004".into(), "ST1-03".into()]));
        game.players[0]
            .battle
            .push(Instance::new(3, vec!["RB1-004".into()]));
        assert_eq!(crate::effective_dp(&game, &registry, 1), 6000);
        assert_eq!(crate::effective_dp(&game, &registry, 2), 2000);
        assert_eq!(crate::effective_dp(&game, &registry, 3), 2000);
        game.turn = 1;
        assert_eq!(crate::effective_dp(&game, &registry, 1), 4000);
        game.turn = 0;
        game.players[1].security = vec!["ST1-02".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert!(engine.committed().players[1].security.is_empty());
    }
}
