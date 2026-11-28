//! EX6-022 Angewomon（エンジェウーモン） — Digimon / Yellow / Lv.5 / DP 6000 / play 7 / Ultimate / Vaccine / [Archangel].
//! Digivolve: Yellow·Purple Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] If you have [Mirei Mikagura], 1 of your opponent's Digimon gains
//!     ＜Security A. -2＞ until the end of their turn. If you don't have one, you may play 1
//!     [Mirei Mikagura] from your hand without paying the cost.
//! [Inherited]
//!   [Your Turn] While this Digimon has the [Angel] or [Three Great Angels] trait, it gains ＜Alliance＞.
//! [Security] (none)

use crate::card_query::catalog::ex6_022 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_022::SECA_PICK;

/// "[Mirei Mikagura]" — the printed EX6-074 (the only card with this name).
fn is_mirei(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_1)
}

/// "1 [Mirei Mikagura]" hand-play candidate (any Tamer named [Mirei Mikagura]).
fn mirei_playable(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.matches_name(&query::NAME_EXACT_1)
}

/// The carrier's top trait gate for the inherited ＜Alliance＞ grant.
fn angel_or_tga(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex6_022::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex6_022::TRAIT_EXACT_2.matches(&d)
}

fn play_mirei_if_absent(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, is_mirei) {
        play_one_card_from_zones(ctx, &[Zone::Hand], mirei_playable)
    } else {
        Ok(Outcome::Nothing)
    }
}

/// `[On Play]`/`[When Digivolving]` resolves each condition from the current board.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, is_mirei) {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_PICK)?
        else {
            return play_mirei_if_absent(ctx);
        };
        Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-2),
                duration: until_their_turn_end(ctx),
            }],
            |ctx, _applied| play_mirei_if_absent(ctx),
        ))
    } else {
        play_mirei_if_absent(ctx)
    }
}

fn alliance_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| angel_or_tga(&d))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-022",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARCHANGEL],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] If you have [Mirei Mikagura], 1 of your opponent's Digimon gains ＜Security A. -2＞ until the end of their turn. If you don't have one, you may play 1 [Mirei Mikagura] from your hand without paying the cost.",
            "【登場時】【進化時】自分の「御神楽ミレイ」がいるなら、相手のターン終了まで、相手のデジモン1体に≪Sアタック-2≫を与える。自分の「御神楽ミレイ」がいないなら、自分の手札から、「御神楽ミレイ」1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】若場上存在我方「御神樂米蕾」，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-2》。若場上不存在我方「御神樂米蕾」，從我方手牌中，1張「御神樂米蕾」不需耗費消耗值即可登場。",
            "【登场时】【进化时】若我方的场上存在“御神乐美丽”，则直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》效果。若我方的场上不存在“御神乐美丽”，则可以从我方的手牌中，不支付费用登场1张“御神乐美丽”。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: alliance_grant_condition,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MIREI: CardDef = CardDef {
        number: "T-MIREI",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple, Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Angel] host so a buried Angewomon's inherited ＜Alliance＞ grant sees an Angel top.
    static ANGEL_HOST: CardDef = CardDef {
        number: "T-AH",
        name: "AngelHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PH",
        name: "PlainHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with a [Mirei] in play → an opponent Digimon gains ＜Security A. -2＞.
    #[test]
    fn on_play_with_mirei_grants_seca_minus_two() {
        let reg = Registry::new(vec![&CARD, &MIREI, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // enough to hard-play the cost-7 Angewomon
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MIREI"])); // a [Mirei Mikagura] in play
        g.players[0].hand = vec!["EX6-022".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-2)),
            "opponent Digimon gained ＜Security A. -2＞"
        );
    }

    // [On Play] with NO [Mirei] in play → may play 1 [Mirei] from hand for free.
    #[test]
    fn on_play_without_mirei_plays_one_free() {
        let reg = Registry::new(vec![&CARD, &MIREI, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-022".into(), "T-MIREI".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            // `play_one_card_from_zones` raises a ChooseCards (min 0 / max 1) — pick the [Mirei].
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                .any(|i| i.stack() == vec!["T-MIREI".to_string()]),
            "the [Mirei Mikagura] entered the field"
        );
        // Free play: only the 7 for Angewomon left memory (10 → 3), the Mirei play cost nothing.
        assert_eq!(c.memory, before - 7, "[Mirei] was played for free");
    }

    // effect[1] `[When Digivolving]`: the same body off the DIGIVOLVE entry (both tests above enter
    // through `[On Play]`) — Angewomon digivolves onto the Yellow Lv.4 for 3 with a [Mirei Mikagura]
    // already in play, so the ＜Security A. -2＞ branch runs.
    #[test]
    fn when_digivolving_with_mirei_grants_seca_minus_two() {
        let reg = Registry::new(vec![&CARD, &MIREI, &OPP, &ANGEL_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AH"])); // the Yellow Lv.4 digivolve source
        g.players[0].battle.push(inst(2, &["T-MIREI"])); // a [Mirei Mikagura] in play
        g.players[0].hand = vec!["EX6-022".into()];
        g.players[0].deck = vec!["T-PH".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])], // the ＜Security A. -2＞ target
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-AH".to_string(), "EX6-022".to_string()]),
            "Angewomon digivolved onto the Yellow Lv.4"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-2)),
            "opponent Digimon gained ＜Security A. -2＞"
        );
        assert_eq!(c.memory, 10 - 3, "the Yellow Lv.4 digivolve line cost 3");
    }

    // Inherited ＜Alliance＞: buried under an [Angel] host on YOUR turn → the host gains ＜Alliance＞.
    #[test]
    fn inherited_alliance_under_angel_host_your_turn() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX6-022", "T-AH"])); // Angewomon buried, [Angel] top
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "the [Angel] host gains ＜Alliance＞ from the buried Angewomon on your turn"
        );
    }

    // Inherited ＜Alliance＞ negative: a non-Angel/3GA top → no grant.
    #[test]
    fn inherited_alliance_not_granted_for_plain_top() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX6-022", "T-PH"])); // plain (non-Angel) top
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "a non-[Angel]/[Three Great Angels] top gains no ＜Alliance＞"
        );
    }

    // Inherited ＜Alliance＞ is [Your Turn] only: on the opponent's turn it is inactive.
    #[test]
    fn inherited_alliance_inactive_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX6-022", "T-AH"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "[Your Turn] grant is inactive on the opponent's turn"
        );
    }
}
