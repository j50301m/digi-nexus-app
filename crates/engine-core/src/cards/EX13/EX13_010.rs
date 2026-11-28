//! EX13-010 Growlmon（グラウモン）.
//! Red Digimon / Lv.4 / DP 6000 / play 6 / Champion / Virus / 魔竜型.
//! Digivolve: red Lv.3: Cost 2.
//! 【移動時】【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪突進≫を得て、DP+3000。
//! Inherited: 【お互いのターン】このデジモンのDP消滅効果の上限+2000。
//! Security: none.
//! Q7231: an eligible deletion target must be selected.
//! Q7232: choosing a protected target that survives still satisfies the no-deletion condition.
//! Q7233/Q7234: only written numeric DP-deletion thresholds increase, not a live-DP reference.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_010::DELETE;
fn delete_or_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE,
    )?;
    delete_or_else(ctx, target, move |_| {
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::Raid,
                duration: Duration::ThisTurn,
            },
            Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            },
        ]))
    })
}
pub static CARD: CardDef = CardDef {
    number: "EX13-010",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::DARK_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving]",
                "【移動時】【進化時】",
                "【移動時】【進化時】",
                "【移动时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If this effect didn't delete, this Digimon gains ＜Raid＞ and +3000 DP for the turn.",
                "【移動時】【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪突進≫を得て、DP+3000。",
                "【移動時】【進化時】消滅對方1隻DP值4000以下的數碼寶貝。若以此效果沒有消滅，在回合結束前，此數碼寶貝獲得《突進》、DP值+3000。",
                "【移动时】【进化时】消灭对方1只DP不高于4000的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝获得《突进》效果，且DP+3000。",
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
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_buff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_buff(ctx),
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
