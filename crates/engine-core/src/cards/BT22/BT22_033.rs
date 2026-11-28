//! BT22-033 Mediamon（メディアモン） — Digimon / Yellow·Blue / Lv.4 / DP 6000 / play 6 / Sup./Appmon / Media Player.
//! Digivolve: 黄青 Lv.3から3; 全 並から3 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Musimon] & [Recomon] & [Mcmon]: Cost 0 (3 named
//!     materials → 6 ordered pairs, Q5214).
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -4000 DP for the turn.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, you may play 1 level 3 Digimon card
//!     with the [Appmon] trait from your hand without paying the cost.
//!   [Link DP] +3000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//!   [Link Effect] [When Attacking] You may play 1 level 3 Digimon card with the [Appmon] trait from
//!     your hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - `[App Fusion]` (§8-4): 3 named materials → 6 ordered {from,link} pairs, cost 0 (Q5214).
//!
//! - `[On Play]/[When Digivolving]`: 1 opponent Digimon -4000 DP for the turn (mandatory pick).
//!
//! References: §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_033::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_033::LINK_ATTACK_GATE;
use crate::decision::prompt::catalog::bt22_033::LINKED_PLAY_GATE;

/// A Lv.3 Digimon card with the [Appmon] trait (the free-play candidate).
fn lv3_appmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt22_033::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]/[When Digivolving]`: 1 opponent Digimon -4000 DP for the turn.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[Your Turn][OPT]` `When::AnyLinked` (host == self): play a Lv.3 [Appmon] Digimon from hand free.
fn when_linked_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv3_appmon, &LINKED_PLAY_GATE)
}

/// `[Link Effect] [When Attacking]` (`ActiveAt::Link`, runs on the host): play a Lv.3 [Appmon] free.
fn link_when_attacking(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv3_appmon, &LINK_ATTACK_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-033",
    name: "メディアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MEDIA_PLAYER],
    attribute: Attribute::Entertainment,
    form: Form::AppSuper,
    app_fusion: &[
        AppFusionReq {
            link_card: "レコモン",
            from_name: "ミュージモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エムシーモン",
            from_name: "ミュージモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ミュージモン",
            from_name: "レコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エムシーモン",
            from_name: "レコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ミュージモン",
            from_name: "エムシーモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "レコモン",
            from_name: "エムシーモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, you may play 1 level 3 Digimon card with the [Appmon] trait from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分の手札から、特徴に「アプモン」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，從我方手牌中，1張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，可以从我方的手牌中，不支付费用登场1张拥有“应用兽”特征的Lv.3数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 level 3 Digimon card with the [Appmon] trait from your hand without paying the cost.",
                "【アタック時】自分の手札から、特徴に「アプモン」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方手牌中，1張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌中，不支付费用登场1张拥有“应用兽”特征的Lv.3数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP3: CardDef = CardDef {
        number: "T-A3",
        name: "App3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn app_fusion_six_ordered_pairs() {
        assert_eq!(CARD.app_fusion.len(), 6);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        for &(a, b) in &[
            ("ミュージモン", "レコモン"),
            ("レコモン", "エムシーモン"),
            ("エムシーモン", "ミュージモン"),
        ] {
            assert!(pairs.contains(&(a, b)));
            assert!(pairs.contains(&(b, a)));
        }
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [On Play] (effect index 0): playing Mediamon gives 1 opponent Digimon -4000 DP for the turn.
    #[test]
    fn on_play_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-033".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 2000, "6000 - 4000 = 2000");
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): same debuff body, driven via a digivolve.
    #[test]
    fn when_digivolving_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S3"])); // yellow Lv.3 source
        g.players[0].hand = vec!["BT22-033".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 2000, "6000 - 4000 = 2000");
    }

    // [Link Effect][When Attacking] (effect index 3, `ActiveAt::Link`, runs on the host, not OPT):
    // with Mediamon linked, the host attacking offers to play a Lv.3 [Appmon] from hand for free.
    #[test]
    fn link_when_attacking_plays_lv3_appmon_free() {
        let reg = Registry::new(vec![&CARD, &APP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-A3"])); // the [Appmon] host
        g.players[0].hand = vec!["BT22-033".into(), "T-A3".into()]; // Mediamon link + a free-play target
        g.players[1].security = vec!["T-A3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            },
            &[],
        );
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
            |_| {},
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A3")),
            "a Lv.3 [Appmon] was played for free when the linked host attacked"
        );
    }

    // [Your Turn][OPT] AnyLinked: linking an [Appmon] onto Mediamon → play a Lv.3 [Appmon] from hand.
    #[test]
    fn when_linked_plays_lv3_appmon_free() {
        let reg = Registry::new(vec![&CARD, &APP3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-033"])); // Mediamon host
        g.players[0].hand = vec!["T-A3".into(), "T-A3".into()]; // one to link, one to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A3")),
            "a Lv.3 [Appmon] was played for free when Mediamon got linked"
        );
    }
}
