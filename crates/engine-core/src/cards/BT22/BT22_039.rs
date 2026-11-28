//! BT22-039 Ouranosmon（ウラノスモン） — Digimon / Yellow·White / Lv.6 / DP 12000 / play 12 / God/Appmon / Awakening.
//! Digivolve: 黄 Lv.5から4; 全 極から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Entermon] & [Fakemon]: Cost 0 (2 ordered pairs).
//!   ＜Alliance＞ ＜Link +1＞ (Add 1 to this Digimon's maximum links.)
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower [Appmon] trait
//!     Digimon card from your hand without paying the cost.
//!   [All Turns] [Once Per Turn] When any of your Digimon are played, you may link 1 [Appmon] trait
//!     Digimon card from this Digimon's digivolution cards to 1 of your Digimon without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4892 — the `[All Turns]` link may only link a card that HAS ＜Link＞. Q4893 — the `[All Turns]`
//!   box triggers when THIS card itself is played.
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_039::LINK_GATE;
use crate::decision::prompt::catalog::bt22_039::LINK_PICK;
use crate::decision::prompt::catalog::bt22_039::PLAY_GATE;

/// A Lv.4 or lower Digimon card with the [Appmon] trait (the free-play candidate).
fn lv4_appmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt22_039::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]/[When Attacking][OPT]`: play a Lv≤4 [Appmon] Digimon from hand free.
fn play_appmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv4_appmon, &PLAY_GATE)
}

/// `[All Turns][OPT]` `When::WhenPlayed` (own side): link an [Appmon] Digimon from THIS Digimon's own
/// digivolution cards onto itself for free (see the header NARROWING note).
fn when_played_link(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "any of YOUR Digimon are played"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    // [Appmon] Digimon cards in Ouranosmon's own digivolution cards (below top) that carry ＜Link＞.
    let mut cands: Vec<(usize, CardId)> = Vec::new();
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            let is_appmon = ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt22_039::TRAIT_EXACT_1.matches(&d)
            });
            if is_appmon && ctx.link_condition_ok(c, ctx.controller, &me) {
                cands.push((si, c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|&(position, _)| (me.clone(), position))
            .collect();
        let Some(card) = ctx
            .choose_under_locations_prompt(&locations, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host: me,
            source: LinkCardSource::OwnStack(card),
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-039",
    name: "ウラノスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AWAKENING],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "フェイクモン",
            from_name: "エンタモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エンタモン",
            from_name: "フェイクモン",
            cost: 0,
        },
    ],
    properties: &[Property::Alliance, Property::LinkPlus(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower [Appmon] trait Digimon card from your hand without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分の手札から、特徴に「アプモン」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張擁有「APP獸」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“应用兽”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon are played, you may link 1 [Appmon] trait Digimon card from this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【お互いのターン】[ターンに1回]自分のデジモンが登場したとき、このデジモンの進化元から、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場時，從此數碼寶貝的進化元中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场时，可以从此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方1只数码宝贝链接。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_appmon(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_played_link(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP: CardDef = CardDef {
        number: "T-AP",
        name: "Appmon0",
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
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // [When Digivolving][When Attacking][Once Per Turn] (effect index 0, one key across both
    // timings, driven via a digivolve): play a Lv.4-or-lower [Appmon] Digimon from hand for free.
    #[test]
    fn when_digivolving_plays_appmon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &APP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"])); // yellow Lv.5 source
        g.players[0].hand = vec!["BT22-039".into(), "T-AP".into()];
        g.players[0].deck = vec!["T-AP".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AP")),
            "the [Appmon] was played for free"
        );
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::LinkPlus(1)));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 4)
        );
    }

    // [All Turns][OPT] WhenPlayed: playing a Digimon → link an [Appmon] from Ouranosmon's dvc onto self.
    #[test]
    fn when_played_links_appmon_from_own_stack() {
        let reg = Registry::new(vec![&CARD, &APP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // Ouranosmon with an [Appmon] (T-AP) as a digivolution card (below the top).
        g.players[0].battle.push(inst(1, &["T-AP", "BT22-039"]));
        g.players[0].hand = vec!["T-PL".into()]; // a Digimon to play → fires the observer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-AP")),
            "the [Appmon] from Ouranosmon's dvc linked onto Ouranosmon for free"
        );
    }
}
