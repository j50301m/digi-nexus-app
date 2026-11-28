//! EX9-019 WereGarurumon: Sagittarius Mode（ワーガルルモン：サジタリウスモード） — Blue/Black Digimon, Lv.5, DP 8000, play cost 8,
//!   Ultimate, [Beastkin]/[ADVENTURE], Vaccine.
//! Digivolve: Blue/Black Lv.4: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] [WereGarurumon]: Cost 1.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in name or w/[ADVENTURE]
//!        trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until their
//!     turn ends.
//!   [Your Turn] When any of your Digimon or Tamers with [Greymon] or [Matt Ishida] in their names
//!     are played or any of your Digimon digivolve into a Digimon with [Greymon] in its name, this
//!     Digimon may digivolve into a Digimon card with [Garurumon] in its name in the hand without
//!     paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! Q&A:
//!   Q4762 — the [Your Turn] effect can NOT activate when THIS card digivolves into a card with
//!           [Greymon] in its name (the self-digivolve mirror of EX9-012 Q4754).
//!
//! References: Q3849, §16-12, §16-26, §4-24.

use crate::card_query::catalog::ex9_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_019::DEDIG_PICK;
use crate::decision::prompt::catalog::ex9_019::EVO_CARD;
use crate::decision::prompt::catalog::ex9_019::EVO_GATE;
use crate::decision::prompt::catalog::ex9_019::NO_SUSPEND_PICK;

/// The opponent's battle-area "Digimon or Tamer" instances (not gated on suspend state — the
/// "can't suspend" lock is gained even if the target currently can't suspend; EX7-022 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon or Tamer can't suspend until their turn ends.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &NO_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

/// The free-digivolve payoff shared by both trigger halves: "this Digimon may digivolve into a
/// [Garurumon]-name Digimon card in the hand without paying the cost." SELF is the target; the hand
/// card's printed lines must accept self's current top (only the cost is waived, §16-26).
fn free_digivolve_self_into_garurumon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut cards: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GARURUMON.matches(&d)
        });
        if ok && ctx.blast_digivolve_sources(card).contains(&me) {
            cards.push(hand_index);
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVO_GATE, |ctx| {
        let picked = ctx.pick_from_cards_prompt(
            cards
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect(),
            1,
            1,
            &EVO_CARD,
        )?;
        let Some(into) = picked.first().and_then(|&i| cards.get(i)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: *into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn]` `When::WhenPlayedOrYouDigivolve`: your [Greymon]-name Digimon is played, OR your
/// Digimon digivolves into a [Greymon]-name card → the free-digivolve payoff. Q4762: a SELF
/// digivolve (into a [Greymon] card) does NOT fire it.
fn played_or_digivolve_greymon_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false; // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    your_played_or_digivolved(ctx).into_iter().any(|subject| {
        if subject == me {
            return false; // Q4762: self digivolving into [Greymon] can't fire this box
        }
        if crate::find_instance(ctx.game, &subject).map(|(p, _)| p) != Some(ctx.controller)
            || !ctx.matches_name(&subject, &query::NAME_CONTAINS_GREYMON)
        {
            return false;
        }
        true
    })
}

fn played_or_digivolve_greymon(ctx: &ActivationCtx) -> RunResult {
    free_digivolve_self_into_garurumon(ctx)
}

/// `[Your Turn]` `When::WhenTamerPlayed`: your [Matt Ishida]-name Tamer is played → the free-digivolve
/// payoff (the Tamer-play half the Digimon-gated dual-event box never sees).
fn tamer_played_matt_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller || !ctx.matches_name(iid, &query::NAME_CONTAINS_3) {
            return false;
        }
        true
    })
}

fn tamer_played_matt(ctx: &ActivationCtx) -> RunResult {
    free_digivolve_self_into_garurumon(ctx)
}

/// Inherited `[When Attacking][Once Per Turn]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn inherited_dedigivolve(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-019",
    name: "ワーガルルモン：サジタリウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Blue/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] [WereGarurumon]: Cost 1.
        DigivolveReq {
            name_exact: Some("ワーガルルモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Garurumon] in name: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "observe-play-digivolve",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon or Tamers with [Greymon] or [Matt Ishida] in their names are played or any of your Digimon digivolve into a Digimon with [Greymon] in its name, this Digimon may digivolve into a Digimon card with [Garurumon] in its name in the hand without paying the cost.",
                "【自分のターン】名称に「グレイモン」/「石田ヤマト」を含む自分のデジモン/テイマーが登場したときか、自分のデジモンが名称に「グレイモン」を含むデジモンに進化したとき、このデジモンを手札の名称に「ガルルモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【我方回合】我方名稱包含「暴龍獸」/「石田大和」的數碼寶貝/馴獸師登場時、或我方數碼寶貝進化成名稱包含「暴龍獸」的數碼寶貝時，此數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「加魯魯獸」的數碼寶貝卡。",
                "【我方的回合】当我方名称中包含“暴龙兽”/“石田大和”的数码宝贝/驯兽师登场时，或当我方数码宝贝进化成名称中包含“暴龙兽”的数码宝贝时，可以不支付费用将此数码宝贝进化成手牌中的名称中包含“加鲁鲁兽”的数码宝贝卡牌。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    played_or_digivolve_greymon_trigger,
                )),
                run: |ctx| played_or_digivolve_greymon(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(tamer_played_matt_trigger)),
                run: |ctx| tamer_played_matt(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BB4: CardDef = CardDef {
        number: "T-BB4",
        name: "Blueblackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Oppmentor",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.4 to hard-play (fires the [Your Turn] play half).
    static GREYMON4: CardDef = CardDef {
        number: "T-GREY4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Garurumon]-name Lv.6 hand card whose line accepts a Lv.5 [Beastkin] top.
    static GARURU6: CardDef = CardDef {
        number: "T-GARU6",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: a Tamer is a legal target for the can't-suspend lock (Digimon OR Tamer).
    // A [Matt Ishida] Tamer (the [Your Turn] Tamer-play trigger) and a filler for decks/security.
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0) end-to-end: paying the printed play cost locks an opponent's
    // suspend.
    #[test]
    fn on_play_end_to_end_locks_opponent_suspend() {
        let reg = Registry::new(vec![&CARD, &BB4, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-019".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-019")),
            "it entered play"
        );
        assert_eq!(c.memory, 9 - 8, "the printed play cost was paid");
        // The lock is observable on THEIR turn: the restricted Digimon cannot declare an attack
        // (attacking suspends).
        act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            !crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 10, .. })),
            "it can't suspend until their turn ends → no attack"
        );
    }

    // [When Digivolving] (effect index 1) end-to-end: the same lock off the digivolve registration.
    #[test]
    fn when_digivolving_end_to_end_locks_opponent_suspend() {
        let reg = Registry::new(vec![&CARD, &BB4, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BB4"]));
        g.players[0].hand = vec!["EX9-019".into()];
        g.players[0].deck = vec!["T-BB4".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].deck = vec!["T-OPP".into(); 3];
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
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-019"),
            "it sits on its source"
        );
        act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            !crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 10, .. })),
            "it can't suspend until their turn ends → no attack"
        );
    }

    // [Your Turn] (effect index 3): playing a [Matt Ishida] Tamer lets this Digimon digivolve into
    // a [Garurumon]-name hand card for free.
    #[test]
    fn matt_ishida_play_offers_free_digivolve_into_garurumon() {
        let reg = Registry::new(vec![&CARD, &BB4, &GARURU6, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-019"]));
        g.players[0].hand = vec!["T-MATT".into(), "T-GARU6".into()];
        g.players[0].deck = vec!["T-BB4".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Garurumon]-name hand card
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GARU6"),
            "it digivolved into the [Garurumon]-name card for free"
        );
    }

    // Inherited [When Attacking][OPT] (effect index 4): the carrier attacking ＜De-Digivolve 1＞s an
    // opponent Digimon.
    #[test]
    fn inherited_attack_dedigivolves_end_to_end() {
        let reg = Registry::new(vec![&CARD, &BB4, &OPP, &GARURU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-019", "T-GARU6"])); // the carrier wearing the box
        g.players[1].battle.push(inst(10, &["T-BB4", "T-OPP"])); // 1 digivolution card
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack()),
            Some(vec!["T-BB4".to_string()]),
            "＜De-Digivolve 1＞ stripped the top card"
        );
    }

    #[test]
    fn on_play_locks_opp_tamer_suspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let answers = [Answer::Iids(vec![11])];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-TAMER"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-019".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::Restrict {
                        iid: expected_instance_0,
                        restriction: Restriction::Suspend,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(11)))),
                "locks the chosen Tamer from suspending, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn]: playing a [Greymon]-name Digimon lets EX9-019 free-digivolve into a
    // [Garurumon]-name hand card. Revert-proof: only a hand card whose line accepts EX9-019's Lv.5
    // top is offered.
    #[test]
    fn greymon_play_offers_free_digivolve_into_garurumon() {
        let reg = Registry::new(vec![&CARD, &BB4, &GREYMON4, &GARURU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BB4", "EX9-019"]));
        g.players[0].hand = vec!["T-GREY4".into(), "T-GARU6".into()];
        g.players[0].deck = vec!["T-BB4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_evo_gate = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("decision");
            let is_evo_gate = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&EVO_GATE);
            if crate::card_test_choices::has_offered_selection(&e) && (is_evo_gate) {
                saw_evo_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if is_evo_gate => {
                    saw_evo_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_evo_gate,
            "the free-digivolve gate was offered on a [Greymon] play"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().iter().any(|s| s == "EX9-019"))
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GARU6"),
            "EX9-019 digivolved into the [Garurumon]-name hand card for free"
        );
    }

    // Inherited [When Attacking][OPT]: ＜De-Digivolve 1＞ 1 opponent Digimon.
    #[test]
    fn inherited_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &BB4]);
        let answers = [Answer::Iids(vec![10])];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[1].battle.push(inst(10, &["T-BB4", "T-OPP"])); // sourced ⇒ de-digivolvable
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-019".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        match inherited_dedigivolve(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::DeDigivolve {
                        iid: expected_instance_0,
                        max: 1
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "＜De-Digivolve 1＞ the chosen opponent Digimon, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
