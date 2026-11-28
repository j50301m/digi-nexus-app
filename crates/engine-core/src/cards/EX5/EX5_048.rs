//! EX5-048 Etemon（エテモン） — Digimon / Black·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Puppet].
//! Digivolve: Black·Yellow Lv.4: Cost 4 (§4-24 dump row `["black","yellow"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.4 w/[Sukamon] in name: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon
//!     gets -3000 DP and gains "[Start of Your Main Phase] This Digimon attacks."
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may reveal the top 3
//!     cards of your deck. You may play 1 black or yellow Digimon card with a play cost of 3 or less
//!     among them without paying the cost. Trash the rest.
//! [Security] (none)
//! Q&A: Q3625 — if the SAME Digimon receives two "[Start of Your Main Phase] This Digimon attacks"
//!   grants (from two Etemon), it still attacks only ONCE.

use crate::cards::prelude::*;

const IDX_GRANTED_ATTACK: usize = 3;

use crate::decision::prompt::catalog::ex5_048::DEBUFF_GRANT_PICK;
use crate::decision::prompt::catalog::ex5_048::PLAY_PICK;
use crate::decision::prompt::catalog::ex5_048::REVEAL_GATE;

/// "a black or yellow Digimon card with a play cost of 3 or less" — printed-cost gate.
fn black_or_yellow_digimon_le3(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Yellow))
        && d.is_play_cost_at_most(3)
}

/// `[On Play]`/`[When Digivolving]`: pick 1 opponent Digimon → -3000 DP + grant the forced-attack
/// body, both until the end of the opponent's turn.
fn debuff_and_grant_attack(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_GRANT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: -3000,
            duration: dur.clone(),
        },
        Op::GrantEffect {
            targets: vec![target],
            source: "EX5-048".to_string(),
            effect_idx: IDX_GRANTED_ATTACK,
            expires: dur,
        },
    ]))
}

/// Inherited `[Opponent's Turn][OPT]` (`When::WhenOpponentAttacks`): reveal top 3, optionally play 1
/// black/yellow Digimon (play cost ≤3) free, trash the rest.
fn inherited_when_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "you may reveal the top 3 cards" — the optional reveal gate.
    ctx.activate_selection(&REVEAL_GATE, |ctx| {
        Ok(Outcome::reveal(
            ctx.controller,
            3,
            RevealRemainder::Trash,
            |ctx, batch| {
                let selected = ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &ctx.revealed(&batch.clone()),
                        black_or_yellow_digimon_le3,
                        0,
                        1,
                        &PLAY_PICK,
                    ),
                )?;
                let Some(offset) = selected.first().copied() else {
                    return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
                };
                Ok(Outcome::then_sequence(
                    vec![Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |_, _| Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }])),
                ))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[3] `ActiveAt::Granted` + `When::StartOf(Phase::Main)`: the granted "This Digimon attacks"
/// body — a forced attack by the recipient at its controller's main phase.
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX5-048",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Black·Yellow Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Sukamon] in name: Cost 3 (`name` = contains match).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon gets -3000 DP and gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-3000し、「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-3000，並造成「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-3000，并给与其“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, you may reveal the top 3 cards of your deck. You may play 1 black or yellow Digimon card with a play cost of 3 or less among them without paying the cost. Trash the rest.",
                "【相手のターン】［ターンに1回］相手のデジモンがアタックしたとき、自分のデッキの上から3枚オープンできる。その中の黒/黄の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可以從我方卡組最上面翻開3張卡片。其中1張黑色/黃色登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于3的黑色/黄色数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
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
                run: |ctx| debuff_and_grant_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_and_grant_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_opponent_attacks(ctx),
            },
        ),
        // effect[3] — the GRANTED "This Digimon attacks" body (ActiveAt::Granted keeps it out of the
        // printed sweeps; installed onto an opponent Digimon by effect[0]/[1]).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLACK3: CardDef = CardDef {
        number: "T-BLK3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK4: CardDef = CardDef {
        number: "T-BLK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_ATK: CardDef = CardDef {
        number: "T-OATK",
        name: "OppAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.level == Some(4) && r.cost == 3)
        );
    }

    // [On Play]: -3000 DP AND install the granted forced-attack body on the chosen opponent Digimon.
    #[test]
    fn on_play_debuffs_and_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-048".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 7000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 4000, "7000 - 3000 debuff");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("alive");
        assert!(
            opp.installed()
                .iter()
                .any(|i| i.source == "EX5-048" && i.effect_idx == IDX_GRANTED_ATTACK),
            "granted forced-attack body installed"
        );
    }

    // [When Digivolving] (effect index 1): the same debuff-and-grant body off a real Black Lv.4
    // digivolution.
    #[test]
    fn when_digivolving_debuffs_and_grants_forced_attack() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &BLACK4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLK4"]));
        g.players[0].hand = vec!["EX5-048".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPPD"]));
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
            crate::effective_dp(c, &reg, 10),
            7000 - 3000,
            "the chosen opponent Digimon took -3000 DP"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.installed().is_empty()),
            "…and carries the granted forced-attack body"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6 - 4,
            "the Black Lv.4 line cost 4"
        );
    }

    // The granted body: on the opponent's own main phase, the granted Digimon is forced to attack.
    #[test]
    fn granted_digimon_forced_to_attack_on_its_main_phase() {
        let reg = Registry::new(vec![&CARD, &OPP_ATK]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advancing lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.next_iid = 40;
        let mut atk = inst(1, &["T-OATK"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "EX5-048".to_string(),
            effect_idx: IDX_GRANTED_ATTACK,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 has no security → the forced player-attack wins for p1 (revert-proof: without the
        // granted body the attack never happens and p1 doesn't win).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the forced attacker suspended on declaration"
        );
    }

    // Inherited [Opponent's Turn][OPT]: opp attacks → reveal 3 → play the black ≤3 Digimon → trash rest.
    #[test]
    fn inherited_opp_attack_reveals_and_plays_black_le3() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &BLACK4, &FILL, &OPP_ATK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        // iid 1: a carrier over a buried Etemon (inherited box live) on p0's side.
        g.players[0].battle.push(inst(1, &["EX5-048", "T-BLK4"]));
        // p0's deck top 3 = BLACK3 (o0), BLACK4 (o1, cost 4 → ineligible), FILL (o2, blue).
        g.players[0].deck = vec!["T-FILL".into(), "T-BLK4".into(), "T-BLK3".into()];
        g.players[0].security = vec!["T-FILL".into()]; // absorbs the player-attack (no mid-test game-over)
        g.players[1].battle.push(inst(10, &["T-OATK"])); // opp attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // BLACK3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BLK3")),
            "the black cost-3 Digimon was played free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BLK4"),
            "the ineligible cost-4 was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the filler was trashed"
        );
    }
}
