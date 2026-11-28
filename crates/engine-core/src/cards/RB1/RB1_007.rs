//! RB1-007 グレイモン — Red Lv.4 Digimon; DP 5000; play cost 5; 成熟期; ワクチン種; 恐竜型.
//! Digivolve: Red Lv.3 for 2. Inherited/security: none.
//! Main: 【自分のターン】このデジモンの進化元に「アグモン」がある間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。
//! Q4115: exact アグモン, not アグモン博士 or トイアグモン.
//! 〈ルール〉カードナンバー:「P-010」としても扱い、デッキに「P-010」とあわせて4枚まで入れられる。

use crate::card_query::catalog::rb1_007 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "RB1-007",
    also_card_numbers: &["P-010"],
    name: "グレイモン",
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.this_instance().is_some_and(|instance| {
                    instance
                        .under_cards(ctx.registry)
                        .any(|(_, card)| card.matches_name(&query::AGUMON))
                })
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_agumon_grants_an_extra_check_but_similar_names_do_not() {
        let registry = Registry::new(crate::cards::all_cards());
        for (source, checks) in [("P-009", 2), ("BT1-011", 1), ("BT9-032", 1)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 1;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![source.into(), "RB1-007".into()]));
            game.players[1].security = vec!["ST1-02".into(); 3];
            game.turn = 1;
            assert!(
                !crate::collect_modifiers(&game, &registry, 1)
                    .contains(&Modifier::Keyword(Property::SecurityAttack(1)))
            );
            game.turn = 0;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[1].security.len(),
                3 - checks,
                "{source}"
            );
        }
    }
}
