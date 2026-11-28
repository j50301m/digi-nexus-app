//! EX13-007 Guilmon（ギルモン）.
//! Red Digimon / Lv.3 / DP 1000 / play 3 / Rookie / Virus / 爬虫類型.
//! Digivolve: red Lv.2: Cost 0.
//! 【移動時】【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、名称に「デュークモン」を含むデジモンカードか赤のテイマーカード1枚を手札に戻せる。
//! Inherited: 【お互いのターン】このデジモンのDP消滅効果の上限+2000。
//! Security: none.
//! Q7223: after trashing the hand card, returning a card may still be declined.
//! Q7224/Q7225: only written numeric DP-deletion thresholds increase, not a live-DP reference.

use crate::card_query::catalog::ex13_007::GALLANTMON;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_007::{HAND, RETURN, TRASH};

fn recover(ctx: &Ctx) -> RunResult {
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry.get(id).is_some_and(|card| {
                (card.is_digimon_card() && GALLANTMON.matches(&card))
                    || (card.is_tamer_card() && card.has_color(Color::Red))
            })
        })
        .map(|(index, id)| (index, id.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let chosen = ctx.pick_from_cards_zoned_prompt(
        candidates.iter().map(|(_, card)| card.clone()).collect(),
        vec![CardZone::Trash; candidates.len()],
        0,
        1,
        &RETURN,
    )?;
    let Some(&(index, _)) = chosen.first().and_then(|i| candidates.get(*i)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![index],
    }]))
}
static RECOVER: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| recover(ctx)),
});
pub static CARD: CardDef = CardDef {
    number: "EX13-007",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] By trashing 1 card in your hand, you may return 1 Digimon card with [Gallantmon] in its name or 1 red Tamer card from your trash to the hand.",
                "【移動時】【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、名称に「デュークモン」を含むデジモンカードか赤のテイマーカード1枚を手札に戻せる。",
                "【移動時】【登場時】廢除我方手牌1張，從我方廢卡區中，可將1張名稱包含「紅蓮騎士獸」的數碼寶貝卡或紅色馴獸師卡放回手牌。",
                "【移动时】【登场时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张名称中包含“公爵兽”的数码宝贝卡牌或1张红色驯兽师卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] Add 2000 to this Digimon's DP deletion effects' maximums.",
                "【お互いのターン】このデジモンのDP消滅効果の上限+2000。",
                "【雙方回合】此數碼寶貝的DP消滅效果的上限+2000。",
                "【双方的回合】此数码宝贝的DP消灭效果上限+2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RECOVER,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RECOVER,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    ..CardDef::EMPTY
};
