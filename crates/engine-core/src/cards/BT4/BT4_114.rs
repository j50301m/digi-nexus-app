//! BT4-114 AncientGarurumon（エンシェントガルルモン） — Blue Digimon, Lv.6, DP 13000, play cost 12.
//! Digivolve: Lv.5 blue, cost 5.
//! Form: Mega · Attribute: Data · Type: Ancient Animal / Ten Warriors.
//! Effect: [When Attacking][Once Per Turn] You may unsuspend up to 2 of your Digimon with
//!         [Garurumon] in their names or [Hybrid] in their forms.
//!         [On Deletion] You may play 1 blue level 4 or lower Digimon card with [Hybrid] in its form
//!         from your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1279.

use crate::card_query::catalog::bt4_114 as query;
use crate::cards::prelude::*;

/// "a blue level 4 or lower Digimon card with [Hybrid] in its form" — the [On Deletion] play filter.
fn blue_le4_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt4_114::PRINTED_1.matches(&d)
}

use crate::decision::prompt::catalog::bt4_114::PLAY_GATE;
use crate::decision::prompt::catalog::bt4_114::UNSUSPEND_PICK;

fn when_attacking_unsuspend(ctx: &Ctx) -> RunResult {
    // YOUR field Digimon whose top card has [Garurumon] in name OR is [Hybrid] form (Q1279/Q1280).
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                d.matches_name(&query::NAME_CONTAINS_GARURUMON)
                    || d.matches_trait(&query::PRINTED_1)
            })
        })
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing); // no OPT spent (Outcome::Nothing)
    }
    // "up to 2" — labeled mass pick, no gate.
    let chosen = ctx.pick_from_iids_prompt(candidates, 0, 2, &UNSUSPEND_PICK)?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Unsuspend { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-114",
    name: "エンシェントガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 5,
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
        crate::TypeTrait::ANCIENT_ANIMAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] You may unsuspend up to 2 of your Digimon with [Garurumon] in their names or [Hybrid] in their forms.",
                "【アタック時】［ターンに1回］名称に「ガルルモン」を含むか特徴に「ハイブリッド体」を持つ自分のデジモン2体までをアクティブにする。",
                "【攻擊時】［每回合1次］我方至多2隻名稱含有「加魯魯獸」或擁有「混合體」特徵的數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]将我方的最多2只名称中包含“加鲁鲁兽”或拥有“混合体”特征数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 blue level 4 or lower Digimon card with [Hybrid] in its form from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的LV4以下藍色數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的蓝色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(ctx, &[Zone::Hand], blue_le4_hybrid, &PLAY_GATE)
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "ヴォルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [When Attacking]: candidates are AncientGarurumon itself (Garurumon substring, Q1279), the
    // Garurumon, and the Hybrid — but NOT the plain "Othermon". Unsuspend 2.
    #[test]
    fn when_attacking_unsuspends_matching() {
        let reg = Registry::new(vec![&CARD, &GARURU, &HYBRID, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        // AncientGarurumon (unsuspended, the attacker) — entered earlier (no summoning sickness).
        g.players[0].battle.push(inst(1, "BT4-114", false));
        g.players[0].battle.push(inst(2, "T-GARU", true)); // suspended Garurumon
        g.players[0].battle.push(inst(3, "T-HYB", true)); // suspended Hybrid
        g.players[0].battle.push(inst(4, "T-OTH", true)); // suspended non-matching
        // An opponent player to attack.
        g.players[1].security = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // The candidate set must include 1 (self), 2, 3 — not 4.
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(options.contains(&1) && options.contains(&2) && options.contains(&3));
                assert!(!options.contains(&4), "non-matching Digimon excluded");
            }
            other => panic!("unexpected {other:?}"),
        }
        // Unsuspend the two suspended matching Digimon (2 and 3).
        let r = e.answer_choice(Answer::Iids(vec![2, 3]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .unwrap()
                .suspended,
            "non-match stays"
        );
    }

    // effect[1] [On Deletion]: dying lets the controller optionally play a blue Lv≤4 [Hybrid]-form
    // Digimon from hand for free.
    #[test]
    fn on_deletion_plays_blue_hybrid_from_hand() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(20000),
            play_cost: CardNumber::new(20),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HYBRID, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks p0's AncientGarurumon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut def = inst(1, "BT4-114", true); // must be SUSPENDED to be a legal attack target
        def.suspended = true;
        g.players[0].battle.push(def);
        g.players[0].hand = vec!["T-HYB".into()];
        g.players[1].battle.push(inst(10, "T-ATK", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientGarurumon died in combat"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HYB")),
            "the [Hybrid] Digimon was played for free via [On Deletion]"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-HYB"));
    }

    // "up to 2" allows declining: the attacker self-qualifies (Q1279), but the player may pick 0.
    #[test]
    fn when_attacking_may_decline() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        // Only AncientGarurumon (the attacker) on the board — it self-qualifies, so the "up to 2"
        // pick is still offered, but declining (pick none) is legal.
        g.players[0].battle.push(inst(1, "BT4-114", false));
        g.players[1].security = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
    }
}
