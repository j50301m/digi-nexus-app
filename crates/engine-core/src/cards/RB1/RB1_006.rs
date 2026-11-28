//! RB1-006 ガンマモン — Red Lv.3 Digimon; DP 4000; play cost 4; 成長期; ウィルス種; 角竜型.
//! Digivolve: Red Lv.2 for 1. Inherited/security: none.
//! Main: 【自分のターン】赤の自分のテイマーがいる間、このデジモンは、アクティブ状態の相手のデジモンにもアタックできる。
//! 〈ルール〉カードナンバー:「P-058」としても扱い、デッキに「P-058」とあわせて4枚まで入れられる。

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "RB1-006",
    also_card_numbers: &["P-058"],
    name: "ガンマモン",
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CERATOPSIAN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.game.battle(ctx.controller).any(|instance| {
                    top_card_def(ctx.game, ctx.registry, instance.iid()).is_some_and(|card| {
                        card.printed_card_type() == CardType::Tamer
                            && ctx.effective_colors(&instance.iid()).contains(&Color::Red)
                    })
                })
            },
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "upper-passive",
        registrations: &[],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] While you have a red Tamer, this Digimon may also attack your opponent's unsuspended Digimon.",
            "【自分のターン】赤の自分のテイマーがいる間、このデジモンはアクティブ状態の相手のデジモンにもアタックできる。",
            "【我方回合】場上存在我方紅色馴獸師時，此數碼寶貝也可攻擊對方活動狀態的數碼寶貝。",
            "【我方的回合】我方的场上存在红色驯兽师期间，此数码宝贝也可以攻击对方处于活跃状态的数码宝贝。",
        ),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsuspended_attack_needs_an_own_red_tamer() {
        let registry = Registry::new(crate::cards::all_cards());
        for (owner, tamer, allowed) in [
            (0, "BT1-085", true),
            (1, "BT1-085", false),
            (0, "BT1-086", false),
        ] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 1;
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["RB1-006".into()]));
            game.players[owner]
                .battle
                .push(Instance::new(2, vec![tamer.into()]));
            game.players[1]
                .battle
                .push(Instance::new(3, vec!["ST1-02".into()]));
            assert_eq!(
                crate::collect_modifiers(&game, &registry, 1)
                    .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
                allowed
            );
            assert_eq!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(3)
                    }),
                allowed
            );
            let mut engine = Engine::new(game, &registry);
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            };
            if allowed {
                assert_eq!(engine.act(action), StepResult::Idle);
                assert!(
                    engine.committed().players[1]
                        .battle
                        .iter()
                        .all(|instance| instance.iid != 3)
                );
            }
        }
    }
}
