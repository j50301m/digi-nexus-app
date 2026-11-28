//! BT15-064 Megadramon（メガドラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / digivolve Black 3 from Lv.4 /
//!   Ultimate / Virus / [Cyborg]/[SoC].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[SoC] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, place 1 [Machine],
//!     [Cyborg] or [SoC] trait card as this Digimon's bottom digivolution card, and add 1 such card to
//!     the hand. Trash the rest.
//!   [When Attacking] If an [SoC] trait Tamer card is in this Digimon's digivolution cards, delete 1
//!     of your opponent's play cost 3 or lower Digimon or Tamers.
//! [Inherited]
//!   [When Attacking][Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! Q&A: Q2550 — if only 1 [Machine]/[Cyborg]/[SoC] card is revealed it is PLACED (per processing
//!   order) and you can't add one to the hand. Q2551 — the card added to the hand must ALSO have the
//!   [Machine]/[Cyborg]/[SoC] trait.
//!
//! - digivolve: printed Black Lv.4 cost-3 PLUS the special line `[Digivolve] Lv.4 w/[SoC]: Cost 3`.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (one body): reveal 3; among the [Machine]/[Cyborg]/
//!   [SoC] cards, MANDATORILY place 1 under self (bottom) and ADD 1 (a DIFFERENT one) to hand, the rest
//!   → trash (Q2550: with exactly 1 candidate it is placed, nothing added). Owned public slots move
//!   directly under the source, then to hand, then the remaining slots go to trash. A failed placement
//!   does not suppress the independent addition or cleanup; no card takes a temporary trash detour.
//!
//! - effect[2] `[When Attacking]`: if an [SoC] Tamer is among THIS Digimon's digivolution cards, delete
//!   1 opponent Digimon-or-Tamer with play cost ≤3.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_064::GROUP_PLACE_CANDIDATE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_064::GROUP_ADD_CANDIDATE;

use crate::decision::prompt::catalog::bt15_064::ADD_PICK;
use crate::decision::prompt::catalog::bt15_064::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt15_064::DELETE_PICK;
use crate::decision::prompt::catalog::bt15_064::PLACE_PICK;

/// "a [Machine], [Cyborg] or [SoC] trait card" (any card type).
fn machine_cyborg_soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_064::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt15_064::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt15_064::TRAIT_EXACT_3.matches(&d)
}

/// Whether an [SoC]-trait Tamer card sits among instance `iid`'s digivolution cards (the WHOLE stack).
fn soc_tamer_in_stack(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    // The whole stack: the digivolution cards by their print, and the TOP as the board reads it
    // now.
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt15_064::TRAIT_EXACT_3.matches(&d)
    }) || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_tamer() && crate::card_query::catalog::bt15_064::TRAIT_EXACT_3.matches(&d)
    })
}

fn reveal_place_add(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| place_and_add(ctx, batch, me),
    ))
}

fn place_and_add(ctx: &Ctx, batch: RevealBatch, me: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let cand_offsets = revealed_offsets_where(&reveal, machine_cyborg_soc);
    // ONE window: "place 1 under self" and "add 1 DIFFERENT candidate to hand" (Q2550)
    // are roles over the same candidate set — "different" is the window's unconditional cross-role
    // exclusion, and with a single candidate the add role drains to empty exactly as the serial
    // second question used to skip.
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: PLACE_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_PLACE_CANDIDATE.clone()),
                    eligible: cand_offsets.clone(),
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: ADD_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_ADD_CANDIDATE.clone()),
                    eligible: cand_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let place = sets.first().cloned().unwrap_or_default();
    let add = sets.get(1).cloned().unwrap_or_default();
    let mut ops = Vec::new();
    if !place.is_empty() {
        ops.push(Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: place,
            host: me,
            below_top: false,
        });
    }
    if !add.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: add,
        });
    }
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::Sequence(ops))
}

fn when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !soc_tamer_in_stack(ctx, me) {
        return Ok(Outcome::Nothing); // gated on an [SoC] Tamer in the digivolution cards
    }
    // "1 of your opponent's play cost 3 or lower Digimon OR Tamers" — build the OR-pool (Tamers aren't
    // `Filter::opponent_digimon` targets).
    let opp = 1 - ctx.controller;
    let mut options: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(3));
            if ok {
                options.push(inst.iid());
            }
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(options, 1, 1, &DELETE_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[When Attacking][OPT]` (self): ＜De-Digivolve 1＞ 1 opponent Digimon.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-064",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[SoC] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::SOC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】［ターンに1回］相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
            ),
        },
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, place 1 [Machine], [Cyborg] or [SoC] trait card as this Digimon's bottom digivolution card, and add 1 such card to the hand. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つカード1枚をこのデジモンの進化元の下に置き、1枚を手札に加える。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張擁有「機械型」/「生化型」/「SoC」特徵的卡片放置在此數碼寶貝的進化元下面、其中1張卡片加入手牌。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”/“改造型”/“SoC”特征的卡牌置于此数码宝贝的进化源最下方，1张拥有“机械型”/“改造型”/“SoC”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If an [SoC] trait Tamer card is in this Digimon's digivolution cards, delete 1 of your opponent's play cost 3 or lower Digimon or Tamers.",
                "【アタック時】このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、登場コスト3以下の相手のデジモン/テイマー1体を消滅させる。",
                "【攻擊時】若此數碼寶貝的進化元中有擁有「SoC」特徵的馴獸師卡，消滅對方1隻登場消耗值3以下的數碼寶貝/馴獸師。",
                "【攻击时】若此数码宝贝的进化源中存在拥有“SoC”特征的驯兽师卡牌，则消灭对方1只登场费用不高于3的数码宝贝/驯兽师。",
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
                run: |ctx| reveal_place_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_place_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE: CardDef = CardDef {
        number: "T-MCH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static SOC_CARD: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SOC_TAMER: CardDef = CardDef {
        number: "T-ST",
        name: "SocTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (Machine + SoC + filler) → place 1 under (bottom), add 1, trash the filler.
    #[test]
    fn on_play_places_and_adds_and_trashes() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &SOC_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-064".into()];
        // top 3 (offset 0..2): MACHINE, SOC, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-SOC".into(), "T-MCH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut windows_seen = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // ONE merged window: place role takes the first candidate, add role the second.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(e.events().iter().any(|ev| matches!(ev, ClientEvent::Revealed { player: 0, cards } if cards.len() == 3)), "public reveal precedes the roles question");
                    windows_seen += 1;
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(windows_seen, 1, "ONE merged window for place + add");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-064"))
            .expect("メガドラモン");
        // The placed candidate (Machine, offset 0) is at the bottom; the SoC was added to hand.
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-MCH"),
            "placed at the bottom"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SOC".to_string()),
            "added the other candidate to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the non-candidate filler was trashed"
        );
        let events = e.events();
        let placed = events.iter().position(|ev| matches!(ev,
            ClientEvent::DigivolutionAdded { card, .. } if card.card.as_deref() == Some(MACHINE.number))).unwrap();
        let added = events.iter().position(|ev| matches!(ev,
            ClientEvent::Moved { to: Zone::Hand, cards, .. } if cards.iter().any(|c| c.as_deref() == Some(SOC_CARD.number)))).unwrap();
        let trashed = events.iter().position(|ev| matches!(ev,
            ClientEvent::Moved { to: Zone::Trash, cards, .. } if cards.iter().any(|c| c.as_deref() == Some(FILLER.number)))).unwrap();
        assert!(placed < added && added < trashed);
        assert!(!events.iter().any(|ev| matches!(ev,
            ClientEvent::Moved { to: Zone::Trash, cards, .. } if cards.iter().any(|c| c.as_deref() == Some(MACHINE.number)))));
    }

    // Q2550: only 1 candidate revealed → it is PLACED, nothing added.
    #[test]
    fn on_play_single_candidate_placed_no_add() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-064".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-MCH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut windows_seen = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    windows_seen += 1;
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(
            windows_seen, 1,
            "one merged window (single candidate → the add role is drained, nothing added)"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-064"))
            .expect("メガドラモン");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-MCH"),
            "the single candidate placed under"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MCH".to_string()),
            "nothing added (Q2550)"
        );
    }

    // [When Attacking] with an [SoC] Tamer under it → delete a ≤3-cost opponent.
    #[test]
    fn when_attacking_deletes_with_soc_tamer() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SRC4, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Megadramon over an [SoC] Tamer (so an [SoC] Tamer is in its digivolution cards).
        g.players[0].battle.push(inst(1, &["T-ST", "BT15-064"]));
        g.players[1].battle.push(inst(10, &["T-SM"])); // cost-3 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3-cost opponent was deleted"
        );
    }

    // Regression: "play cost 3 or lower" is the target's CURRENT play cost (N2, Q2647 —
    // a `Modifier::PlayCost` on the instance folds in). The printed-4 SRC4 under a −1 buff costs 3
    // NOW and is deletable. (The printed read saw 4 and offered nothing.)
    #[test]
    fn when_attacking_deletes_a_target_whose_current_cost_is_le3() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ST", "BT15-064"]));
        let mut foe = inst(10, &["T-S4"]); // printed 4
        foe.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-1),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "cost 4 − 1 = 3 NOW ⇒ deleted"
        );
    }

    // [When Digivolving]: same reveal-place-add effect, fired by digivolving into Megadramon.
    #[test]
    fn when_digivolving_places_and_adds_and_trashes() {
        let reg = Registry::new(vec![&CARD, &MACHINE, &SOC_CARD, &FILLER, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT15-064".into()];
        // §8-1-3 draw eats the tail first; the reveal-3 set sits below it.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-SOC".into(),
            "T-MCH".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-064"))
            .expect("メガドラモン");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-MCH"),
            "placed at the bottom"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SOC".to_string()),
            "added the other candidate to hand"
        );
    }

    static HOST64: CardDef = CardDef {
        number: "T-HOST64",
        name: "Hostmon64",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_DVC: CardDef = CardDef {
        number: "T-ODVC",
        name: "OppDvc",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][OPT] (self): Megadramon BURIED under a host — attacking still
    // ＜De-Digivolve 1＞'s 1 opponent Digimon.
    #[test]
    fn inherited_when_attacking_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &HOST64, &OPP_DVC, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-064", "T-HOST64"]));
        g.players[1].battle.push(inst(10, &["T-SM", "T-ODVC"])); // Lv.4 over Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the inherited box De-Digivolved the opponent (top peeled)"
        );
    }

    #[test]
    fn digivolve_lines_and_traits() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(CARD.digivolve[1].traits.contains(&"SoC"));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"SoC")
        );
    }
}
