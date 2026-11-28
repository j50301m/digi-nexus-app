//! EX3-052 Jazarichmon（ジャザリッヒモン） — Digimon / Black / Lv.5 / DP 7000 / play 8 / Ultimate / Virus /
//!   [Machine Dragon].
//! Digivolve: Black/Red Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of
//!     your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's
//!     last card.) Then, you may play 1 [Hina Kurihara] from your hand without paying the cost.
//! [Inherited]
//!   [Your Turn] While this Digimon has an [On Play] effect, it gains ＜Security Attack +1＞. (This
//!     Digimon checks 1 additional security card.)
//! [Security] (none)

use crate::card_query::catalog::ex3_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_052::DEDIGI_PICK;

/// A [Hina Kurihara] card (name-exact, §A7 alias-aware).
fn is_hina(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) ＜De-Digivolve 1＞ 1 chosen opponent Digimon (mandatory when a target exists).
    if !ctx.all_digimons(Filter::opponent_digimon()).is_empty()
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    if ops.is_empty() {
        play_one_card_from_zones_step(ctx, &[Zone::Hand], is_hina)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_one_card_from_zones_step(ctx, &[Zone::Hand], is_hina)
        }))
    }
}

/// Inherited `[Your Turn]` ＜Security Attack +1＞ while the carrier holds an `[On Play]` effect.
fn inherited_on_play_security_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid.as_ref().is_some_and(|iid| {
        pctx.game
            .has_effect_timing(pctx.registry, iid, When::OnPlay)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-052",
    name: "ジャザリッヒモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card.) Then, you may play 1 [Hina Kurihara] from your hand without paying the cost.",
            "【登場時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。その後、自分の手札から、「栗原ヒナ」1枚をコストを支払わずに登場できる。",
            "【登場時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，從我方手牌中，1張「栗原陽菜」不需耗費消耗值即可登場。",
            "【登场时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，可以从我方的手牌中，不支付费用登场1张“栗原阳菜”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_on_play_security_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent stack Lv.4 (under) + Lv.5 (top) → ＜De-Digivolve 1＞ trashes the top digivolution card.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oppunder",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A host WITH an [On Play] effect for the inherited grant.
    static ONPLAY_HOST: CardDef = CardDef {
        number: "T-OPH",
        name: "OnPlayHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLH",
        name: "PlainHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: ＜De-Digivolve 1＞ an opponent Digimon (trashes its top digivolution card), then play
    // [Hina Kurihara] from hand for free.
    #[test]
    fn on_play_dedigivolves_and_plays_hina() {
        let reg = Registry::new(vec![&CARD, &BASE4, &HINA, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-052".into(), "T-HINA".into()];
        g.players[1].battle.push(inst(9, &["T-OUND", "T-OTOP"])); // Lv.4 under, Lv.5 top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 9)
                            .and_then(|i| i.stack_top()),
                        Some(&"T-OUND".to_string()),
                        "De-Digivolve resolves before the Hina gate"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The top digivolution card was trashed (De-Digivolve 1) → now the Lv.4 under-card is the top.
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("foe");
        assert_eq!(
            foe.stack_top().map(String::as_str),
            Some("T-OUND"),
            "＜De-Digivolve 1＞ trashed the top"
        );
        // Hina entered as a Tamer for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-HINA")),
            "Hina Kurihara was played for free"
        );
    }

    // Inherited ＜Security Attack +1＞ only while the carrier's top has an [On Play] effect, on YOUR turn.
    #[test]
    fn inherited_security_attack_gated_on_on_play() {
        let reg = Registry::new(vec![&CARD, &ONPLAY_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-052", "T-OPH"])); // host HAS [On Play]
        g.players[0].battle.push(inst(2, &["EX3-052", "T-PLH"])); // host lacks [On Play]
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "host has an [On Play] effect → ＜Security Attack +1＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "no [On Play] effect → no ＜Security Attack +1＞"
        );
        // On the opponent's turn the [Your Turn] grant is off.
        g.turn = 1;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
