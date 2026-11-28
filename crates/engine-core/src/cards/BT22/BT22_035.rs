//! BT22-035 Entermon（エンタモン） — Digimon / Yellow·Black / Lv.5 / DP 8000 / play 8 / Ult./Appmon / Entertainment.
//! Digivolve: 黄黒 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Mediamon] & [Dreammon]: Cost 0 (2 ordered pairs).
//!   ＜Alliance＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or this
//!     Digimon's digivolution cards to this Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, you may play 1 play cost 4 or lower
//!     card with the [Appmon] trait from your hand without paying the cost.
//!   [Link DP] +4000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//!   [Link Effect] [When Linking] To 1 of your opponent's Digimon, give -4000 DP for the turn for each
//!     of your Digimon with the [Appmon] trait.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4881.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_035::LINK_DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_035::LINK_SELF_GATE;
use crate::decision::prompt::catalog::bt22_035::LINK_SELF_PICK;
use crate::decision::prompt::catalog::bt22_035::PLAY_APPMON_GATE;

/// A play-cost-≤4 card with the [Appmon] trait (the free-play candidate).
fn appmon_cost_le4(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt22_035::TRAIT_EXACT_1.matches(&d) && d.is_play_cost_at_most(4)
}

/// `[On Play]/[When Digivolving]`: link a Lv≤4 ＜Link＞ Digimon (hand or own dvc) onto SELF for free.
fn link_le4_to_self(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q4881: must carry ＜Link＞
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_SELF_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_SELF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][OPT]` `When::AnyLinked` (host == self): play a play-cost-≤4 [Appmon] card free.
fn when_linked_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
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
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], appmon_cost_le4, &PLAY_APPMON_GATE)
}

/// `[Link Effect] [When Linking]`: -4000 DP × your [Appmon] Digimon count to 1 opponent Digimon.
fn link_when_linking(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt22_035::TRAIT_EXACT_1),
        )
        .len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing); // -0 = no effect
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINK_DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000 * count,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT22-035",
    name: "エンタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENTERTAINMENT],
    attribute: Attribute::Entertainment,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "ドリーモン",
            from_name: "メディアモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "メディアモン",
            from_name: "ドリーモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 4000,
    properties: &[Property::Alliance],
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
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方手牌中或此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, you may play 1 play cost 4 or lower card with the [Appmon] trait from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分の手札から、特徴に「アプモン」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，從我方手牌中，1張擁有「APP獸」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，可以从我方的手牌中，不支付费用登场1张拥有“应用兽”特征且登场费用不高于4的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] To 1 of your opponent's Digimon, give -4000 DP for the turn for each of your Digimon with the [Appmon] trait.",
                "【リンク時】ターン終了まで、相手のデジモン1体を特徴に「アプモン」を持つ自分のデジモン1体ごとに、DP-4000。",
                "【連線時】在回合結束前，我方每有1隻擁有「APP獸」特徵的數碼寶貝，對方1隻數碼寶貝的DP值-4000。",
                "【链接时】直到回合结束为止，我方场上每存在1只拥有“应用兽”特征的数码宝贝，对方1只数码宝贝的DP-4000。",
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
                run: |ctx| link_le4_to_self(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_to_self(ctx),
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
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_when_linking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP4: CardDef = CardDef {
        number: "T-A4",
        name: "App4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        assert!(CARD.properties.contains(&Property::Alliance));
        assert_eq!(CARD.link_dp, 4000);
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [On Play] (effect index 0): playing Entermon may link a Lv.4-or-lower ＜Link＞ Digimon (from
    // hand) onto itself for free.
    #[test]
    fn on_play_links_hand_card_to_self() {
        let reg = Registry::new(vec![&CARD, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-035".into(), "T-A4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
            |_| {},
        );
        let c = e.committed();
        let ent = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-035"))
            .expect("エンタモン");
        assert!(
            !ent.links().is_empty(),
            "the [Appmon] card linked onto Entermon"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): same link-to-self body, driven via a digivolve.
    #[test]
    fn when_digivolving_links_hand_card_to_self() {
        let reg = Registry::new(vec![&CARD, &SRC4, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S4"])); // yellow Lv.4 source
        g.players[0].hand = vec!["BT22-035".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
            |_| {},
        );
        let c = e.committed();
        let ent = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("エンタモン");
        assert!(
            !ent.links().is_empty(),
            "the [Appmon] card linked onto Entermon"
        );
    }

    // [Your Turn][Once Per Turn] AnyLinked (effect index 2): when Entermon (the host) gets linked,
    // play a play-cost-4-or-lower [Appmon] card from hand for free.
    #[test]
    fn any_linked_plays_appmon_card_free() {
        let reg = Registry::new(vec![&CARD, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-035"])); // Entermon host, already on the field
        g.players[0].hand = vec!["T-A4".into(), "T-A4".into()]; // one to link, one to play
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A4")),
            "a play-cost-4-or-lower [Appmon] was played for free when Entermon got linked"
        );
    }

    // [Link Effect] [When Linking]: linking Entermon onto a host → -4000 × your [Appmon] Digimon count.
    #[test]
    fn link_effect_debuffs_per_appmon() {
        let reg = Registry::new(vec![&CARD, &APP4, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // Two [Appmon] Digimon in play (the host + another) → count 2 → -8000.
        g.players[0].battle.push(inst(1, &["T-HOST"])); // host that Entermon links onto
        g.players[0].battle.push(inst(2, &["T-HOST"])); // another [Appmon] Digimon
        g.players[0].hand = vec!["BT22-035".into()]; // Entermon as a hand link card
        g.players[1].battle.push(inst(20, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 8000,
            "-4000 × 2 [Appmon] Digimon"
        );
    }
}
