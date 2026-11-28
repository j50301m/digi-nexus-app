//! BT5-045 LordKnightmon（ロードナイトモン） — Yellow Digimon, Lv.6, DP 11000, play cost 13, Mega, [Holy Warrior/Royal
//! Knight], Virus.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [When Attacking] You may play a yellow level 3 Digimon card or a yellow Digimon card with
//!         [Warrior] in its type from your hand without paying its memory cost.
//!         [All Turns] For each other Digimon you have in play, this Digimon gets +1000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1332.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_045::PLAY_GATE;

fn play_candidate(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_colors().contains(&Color::Yellow)
        && (def.printed_level().equal_to(3)
            || crate::card_query::catalog::bt5_045::TRAIT_EXACT_1.matches(&def))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], play_candidate, &PLAY_GATE)
}
pub static CARD: CardDef = CardDef {
    number: "BT5-045",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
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
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may play a yellow level 3 Digimon card or a yellow Digimon card with [Warrior] in its type from your hand without paying its memory cost.",
            "【アタック時】自分の手札から、黄のLv.3のデジモンカードか、特徴に「戦士型」を持つ黄のデジモンカード1枚をコストを支払わずに登場できる。",
            "【攻擊時】從我方手牌中，1張黃色Lv.3的數碼寶貝卡，或擁有「戰士型」特徵的黃色數碼寶貝卡不需耗費消耗值即可登場。",
            "【攻击时】可以从我方的手牌中，不支付费用登场1张Lv.3的黄色数码宝贝卡牌或拥有“战士型”特征的黄色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(InstanceFilter::your_digimon().exclude(pctx.self_iid.clone()))
                    .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL_L3: CardDef = CardDef {
        number: "T-YL3",
        name: "YelLv3",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL_WAR: CardDef = CardDef {
        number: "T-YWAR",
        name: "YelWarrior",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::WARRIOR],
        ..CardDef::EMPTY
    };
    static RED_L3: CardDef = CardDef {
        number: "T-RL3",
        name: "RedLv3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [All Turns]: +1000 per OTHER friendly Digimon (2 others → +2000).
    #[test]
    fn dp_scales_with_other_digimon() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(inst(1, "BT5-045"));
        g.players[0].battle.push(inst(2, "T-ALLY"));
        g.players[0].battle.push(inst(3, "T-ALLY"));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // 11000 + 2×1000
    }

    // [When Attacking]: opting in plays a yellow Lv.3 from hand for free; a red Lv.3 is NOT a
    // candidate.
    #[test]
    fn when_attacking_plays_yellow_candidate_free() {
        let reg = Registry::new(vec![&CARD, &YEL_L3, &YEL_WAR, &RED_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, "BT5-045"));
        g.players[0].hand = vec!["T-RL3".into(), "T-YL3".into()]; // only the yellow Lv.3 qualifies
        g.players[1].security = vec!["T-ALLY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // First decision = the labelled "play?" yes/no gate.
        let mut opted = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to play
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the yellow Lv.3 is offered (red Lv.3 excluded).
                    assert_eq!(options.len(), 1, "only the yellow Lv.3 is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-YL3")),
            "the yellow Lv.3 entered the field for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RL3"),
            "the red Lv.3 stayed in hand"
        );
    }
}
