//! BT22-064 Diaboromon（ディアボロモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Unknown /
//!   [Unidentified][CS].
//! Digivolve: Black Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] [Infermon]/Lv.5 w/[CS]
//!   trait: Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [When Digivolving] [When Attacking] You may play 1 [Diaboromon] Token without paying the cost.
//!     (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//!   [All Turns] [Once Per Turn] When any of your other Digimon with the [Unidentified] trait are
//!     played, delete 1 of your opponent's Digimon with the lowest play cost.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: printed Black Lv.5 (cost 4) + the special "[Infermon] OR Lv.5 w/[CS]: Cost 3" — two
//!   sub-lines: a bare-bracket `[Infermon]` name-is line and a Lv.5 [CS]-trait line (both cost 3).
//!
//! References: §16-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_064::DELETE_LOWEST_COST;
use crate::decision::prompt::catalog::bt22_064::PLAY_DIABOROMON_GATE;

/// `[When Digivolving]/[When Attacking]`: optionally play 1 [Diaboromon] Token for free.
fn play_diaboromon(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLAY_DIABOROMON_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT22-Diaboromon-Token".to_string(),
        count: 1,
    }]))
}

/// `[All Turns][Once Per Turn]` `When::WhenPlayed`: when one of your OTHER [Unidentified] Digimon is
/// played, delete 1 opponent Digimon with the lowest play cost.
fn on_unidentified_played_delete_lowest_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "any of your OTHER Digimon with the [Unidentified] trait".
        let played_is_unidentified =
            top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| {
                d.is_digimon() && crate::card_query::catalog::bt22_064::TRAIT_EXACT_1.matches(&d)
            });
        if *player != ctx.controller
            || Some(iid.clone()) == ctx.self_iid.clone()
            || !played_is_unidentified
        {
            return false;
        }
        true
    })
}

fn on_unidentified_played_delete_lowest(ctx: &Ctx) -> RunResult {
    // "delete 1 of your opponent's Digimon with the lowest play cost" (auto-min; ties = labeled pick).
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let costs: Vec<(Iid, CardNumber<i32>)> = opp
        .into_iter()
        // Ruling 56 / Q843: only a Digimon that HAS a play cost is in the comparison. The
        // `i32::MAX` sentinel was right only while a priced rival existed — with none, every
        // cost-less Digimon tied at the "minimum".
        .filter_map(|iid| {
            let c = top_card_def(ctx.game, ctx.registry, &iid)
                .map_or(CardNumber::ABSENT, |d| d.play_cost());
            c.exists().then_some((iid, c))
        })
        .collect();
    let min_cost = CardNumber::lowest(costs.iter().map(|(_, c)| *c));
    if !min_cost.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    let lowest: Vec<Iid> = costs
        .iter()
        .filter(|(_, c)| *c == min_cost)
        .map(|(i, _)| i.clone())
        .collect();
    if lowest.len() == 1 {
        return Ok(match lowest.first() {
            Some(only) => Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]),
            None => Outcome::Nothing,
        });
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_COST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-064",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Infermon] (bare-bracket name-is), cost 3.
        DigivolveReq {
            name_exact: Some("インフェルモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait, cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::CS],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【進化時】【アタック時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）トークン1体をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【进化时】【攻击时】可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon with the [Unidentified] trait are played, delete 1 of your opponent's Digimon with the lowest play cost.",
                "【お互いのターン】[ターンに1回]特徴に「種族不明」を持つ他の自分のデジモンが登場したとき、最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方其他擁有「種族不明」特徵的數碼寶貝登場時，消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方其它拥有“种族不明”特征的数码宝贝登场时，消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_diaboromon(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_diaboromon(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    on_unidentified_played_delete_lowest_trigger,
                )),
                run: |ctx| on_unidentified_played_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_diaboromon_token::CARD as DIABOROMON;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Unidentified] Lv.3 the controller can hard-play to drive the [All Turns] box.
    static UNID3: CardDef = CardDef {
        number: "T-UNID3",
        name: "Unid3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn alliance_and_digivolve_data() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("インフェルモン"))
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [When Digivolving]: opting in plays 1 [Diaboromon] Token; the token (a [Unidentified] Digimon
    // played by effect) then feeds the [All Turns] box → delete the opponent's lowest-cost Digimon.
    #[test]
    fn digivolve_plays_token_and_deletes_lowest_cost() {
        let reg = Registry::new(vec![&CARD, &LV5, &DIABOROMON, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"])); // a black Lv.5 source
        g.players[0].hand = vec!["BT22-064".into()];
        g.players[0].deck = vec!["T-L5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 2 → lowest
        g.players[1].battle.push(inst(11, &["T-PRICEY"])); // cost 12 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the token
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])), // single lowest-cost auto-takes
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-Diaboromon-Token")),
            "a [Diaboromon] token was played by [When Digivolving]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost (2) foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12-cost foe survives"
        );
    }

    // [When Attacking] (effect index 1): attacking (no other ally, so ＜Alliance＞ no-ops) plays 1
    // [Diaboromon] Token for free.
    #[test]
    fn when_attacking_plays_token() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-064"]));
        g.players[1].security = vec!["T-L5".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // Bool: the [When Attacking] "play the token?" gate. Iids([]): decline the ＜Alliance＞
            // ally-suspend the freshly created token now makes available.
            &[Answer::Number(0), Answer::Bool(true), Answer::Iids(vec![])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-Diaboromon-Token")),
            "a [Diaboromon] token was played by [When Attacking]"
        );
    }

    // The [All Turns] box also fires on a HARD-PLAYED [Unidentified] Digimon (not just the token).
    #[test]
    fn hard_played_unidentified_triggers_delete() {
        let reg = Registry::new(vec![&CARD, &UNID3, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-064"])); // Diaboromon on the field
        g.players[0].hand = vec!["T-UNID3".into()]; // a [Unidentified] Digimon to play
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![])); // single lowest auto-takes
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's lowest-cost Digimon was deleted when a [Unidentified] Digimon was played"
        );
    }

    // Regression: "the lowest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-12 under a −11 buff costs 1 NOW:
    // it alone is the lowest and is deleted; the printed-2 survives. (The printed read deleted the
    // 2.)
    #[test]
    fn deletes_the_opponent_whose_current_cost_is_lowest() {
        let reg = Registry::new(vec![&CARD, &UNID3, &CHEAP, &PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-064"]));
        g.players[0].hand = vec!["T-UNID3".into()];
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // printed 2
        let mut pricey = inst(11, &["T-PRICEY"]); // printed 12
        pricey.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-11),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(pricey);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost 12 − 11 = 1 NOW is the lowest ⇒ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the printed-2 is no longer the lowest ⇒ survives"
        );
    }
}
