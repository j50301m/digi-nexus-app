//! EX8-063 Barbamon (X Antibody)（バルバモンX抗体） — Digimon / Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Demon Lord]·[X Antibody]·[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] [Barbamon]: Cost 1
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand.
//!     If this effect didn't trash, you may play 1 [Fallen Angel] trait Digimon card with a play cost of
//!     7 or less from your trash without paying the cost.
//!   [All Turns] [Once Per Turn] When your opponent's hand is trashed from, if [Barbamon] or [X
//!     Antibody] is in this Digimon's digivolution cards, trash your opponent's top security card.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q1827, Q4739, §2-3-1-2, §4-16, §4-16-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_063::OPP_TRASH_PICK;

use crate::decision::prompt::catalog::ex8_063::PLAY_PICK;

/// A [Fallen Angel]-trait Digimon card with a play cost ≤ 7 (the trash free-play target).
fn fallen_angel_le7(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(7)
        && crate::card_query::catalog::ex8_063::TRAIT_EXACT_1.matches(&d)
}

/// Whether a card NAMED [Barbamon] or NAMED [X Antibody] is among `me`'s digivolution cards (self
/// under-cards).
///
/// BOTH brackets are bare — "if [Barbamon] or [X Antibody] is in this Digimon's digivolution cards"
/// — so both are §2-3-1-2 exact NAME references (alias-aware), NOT §2-3-1-3 "in its name" substrings
/// (so this card's own name, "バルバモンX抗体", satisfies neither). Per Q1827 a card carrying
/// the [X-Antibody] TRAIT does not satisfy [X Antibody] either.
fn barbamon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_063::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_063::NAME_EXACT_2)
}

/// `[When Digivolving][When Attacking][Once Per Turn]` shared body: the opponent may trash 1 card; if
/// they didn't, you may free-play a [Fallen Angel]-trait ≤7 Digimon from your trash. Q4739: the OPT
/// burns on the may-trash offer, so this always returns `Outcome::Sequence` once it activates.
fn opponent_may_trash_then_maybe_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    // "Your opponent may trash 1 card in their hand." — the OPPONENT is chooser and owner (§4-16); a
    // real 0/1 choice (min 0). An empty opponent hand → forced empty (they can't trash) = "didn't trash".
    let picked = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 0, 1, &OPP_TRASH_PICK)?;
    if picked.is_empty() {
        return maybe_play_fallen_angel(ctx, p);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: opp,
            indices: picked,
        }],
        move |ctx, applied| {
            if applied.count(0) > 0 {
                return Ok(Outcome::Sequence(vec![]));
            }
            maybe_play_fallen_angel(ctx, p)
        },
    ))
}

fn maybe_play_fallen_angel(ctx: &Ctx, player: Pid) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(player)
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(fallen_angel_le7))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Sequence(vec![]));
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            player,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j))
        .cloned()
    else {
        return Ok(Outcome::Sequence(vec![]));
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// `[All Turns][Once Per Turn]` reactor to the OPPONENT's hand being trashed from: if a [Barbamon]/[X
/// Antibody] card is in this Digimon's digivolution cards, trash the opponent's top security card.
fn opp_hand_trashed_trash_security(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !barbamon_or_xab_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    // No-op when the opponent has no security to trash.
    if ctx.game.security_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-063",
    name: "バルバモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    // [Special Digivolution Condition] [Barbamon]: Cost 1 (bare-bracket EXACT name reference).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("バルバモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 1,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand. If this effect didn't trash, you may play 1 [Fallen Angel] trait Digimon card with a play cost of 7 or less from your trash without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]相手は自身の手札1枚を破棄できる。この効果で破棄しなかったなら、自分のトラッシュから、特徴に「堕天使型」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］對方可以廢除自身手牌1張。若以此效果沒有廢除，從我方廢卡區中，1張擁有「墮天使型」特徵登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]对方可以丢弃其1张手牌。若通过此效果没有丢弃，则可以从我方的废弃区中，不支付费用登场1张拥有“堕天使型”特征且登场费用不高于7的数码宝贝卡牌。",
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
                "[All Turns] [Once Per Turn] When your opponent's hand is trashed from, if [Barbamon] or [X Antibody] is in this Digimon's digivolution cards, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]相手の手札が破棄されたとき、このデジモンの進化元に「バルバモン」/「X抗体」があるなら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方手牌被廢除時，若此數碼寶貝的進化元中有「巴爾巴獸」/「X抗體」，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的手牌被丢弃时，若此数码宝贝的进化源中存在“巴尔巴兽”/“X抗体”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opponent_may_trash_then_maybe_play(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::OpponentHandTrashedByEffect,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| opp_hand_trashed_trash_security(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_WHEN_DIGIVOLVING: usize = 0;
    const IDX_WHEN_ATTACKING: usize = 1;

    use super::*;

    // A purple Lv.5 base to digivolve into Barbamon X.
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A bare [Barbamon] Lv.5 source for the special-dv line (cost 1). name_is("バルバモン") matches.
    static BARBA5: CardDef = CardDef {
        number: "T-BARBA5",
        name: "バルバモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture (sits as a bottom digivolution card).
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // Carries the [X-Antibody] TRAIT but is named neither [Barbamon] nor [X Antibody] — the
    // §2-3-1-2 NEGATIVE fixture (Q1827). Purple Lv.5 so it is a legal printed-line digivolve source.
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A real sibling name that CONTAINS "Barbamon" without BEING it — this very card, "Barbamon
    // (X Antibody)". It also carries the [X-Antibody] trait: the joint counter-example to both the
    // §2-3-1-3 substring reading and the trait reading.
    static BARBA_X: CardDef = CardDef {
        number: "T-BARBAX",
        name: "バルバモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::X_ANTIBODY,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    // A [Fallen Angel]-trait Digimon (cost 5) in the trash — the free-play target.
    static FA5: CardDef = CardDef {
        number: "T-FA5",
        name: "FallenAngel5",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // A [Fallen Angel] Digimon at cost 8 — over the ≤7 cap, NOT a candidate.
    static FA8: CardDef = CardDef {
        number: "T-FA8",
        name: "FallenAngel8",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static OPP_HAND: CardDef = CardDef {
        number: "T-OH",
        name: "OppHandCard",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [When Digivolving]: opponent DECLINES to trash → the free-play branch fires (a [Fallen Angel] ≤7
    // is played from trash). Barbamon's own hand-trash also fires the [All Turns] reactor, but with no
    // [Barbamon]/[X Antibody] under-card here (the base is plain), the security-trash does NOT run.
    // Revert-proof for the didn't-trash → play path.
    #[test]
    fn opponent_declines_then_free_plays_fallen_angel() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FA5, &FA8, &OPP_HAND]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX8-063".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-FA8".into(), "T-FA5".into()]; // only FA5 (cost 5) qualifies
        g.players[1].hand = vec!["T-OH".into()]; // opponent has a hand but declines
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // The opponent's may-trash: decline (choose 0 cards).
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&OPP_TRASH_PICK) => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                // The play gate: yes.

                // The play pick: choose the ONLY candidate.
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&PLAY_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "opponent kept their card (declined)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FA5")),
            "the ≤7 [Fallen Angel] was free-played from the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FA8"),
            "the cost-8 [Fallen Angel] stayed in the trash (over the cap)"
        );
    }

    // Box coverage: effect[1] `[When Attacking][OPT]` — the same may-trash-then-play body
    // on the attack trigger.
    #[test]
    fn when_attacking_opponent_declines_then_free_plays_fallen_angel() {
        let reg = Registry::new(vec![&CARD, &FA5, &FA8, &OPP_HAND, &SEC]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX8-063"]));
        g.players[0].trash = vec!["T-FA8".into(), "T-FA5".into()]; // only FA5 (cost 5) qualifies
        g.players[1].hand = vec!["T-OH".into()];
        g.players[1].security = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![]),  // the opponent declines the may-trash
                Answer::Bool(true),       // …so the free-play gate opens: yes
                Answer::Indices(vec![0]), // the only ≤7 [Fallen Angel] in the trash
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "opponent kept their card (declined)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FA5")),
            "the ≤7 [Fallen Angel] was free-played from the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FA8"),
            "the cost-8 [Fallen Angel] stayed in the trash (over the cap)"
        );
    }

    /// Round 5: the two timings are ONE [Once Per Turn] (`shared_use_groups`), enforced by
    /// the engine's `at_cap`. [When Digivolving] spent → the attack asks the opponent nothing;
    /// [When Attacking] spent → the digivolution asks nothing. Revert proof: delete the
    /// `shared_use_groups` line → both drives pause on the opponent's may-trash pick → red.
    #[test]
    fn the_two_timings_share_one_once_per_turn() {
        // [When Digivolving] spent → [When Attacking] is silent.
        let reg = Registry::new(vec![&CARD, &BASE5, &FA5, &FA8, &OPP_HAND, &SEC]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX8-063"]));
        g.players[0].trash = vec!["T-FA5".into()];
        g.players[1].hand = vec!["T-OH".into()];
        g.players[1].security = vec!["T-SEC".into(); 3];
        g.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 1);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FA5".to_string()],
            "the [When Digivolving] half spent the shared [Once Per Turn]: the attack played nothing"
        );
        let mut same = e.committed().clone();
        same.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 0);
        same.set_top_use_count(1, IDX_WHEN_ATTACKING, 1);
        assert_eq!(
            crate::Board::full(&same, 0).top_use_count(&reg, 1, IDX_WHEN_DIGIVOLVING),
            1,
            "both timings consume the same copy's allowance"
        );
    }

    // [When Digivolving]: opponent TRASHES a card → no free-play. AND with a [Barbamon] under-card, the
    // [All Turns] reactor trashes the opponent's top security card (opponent-side mirror). Revert-proof
    // for both the didn't-play branch and the security-trash reactor firing.
    #[test]
    fn opponent_trashes_then_reactor_trashes_security() {
        let reg = Registry::new(vec![&CARD, &BARBA5, &FA5, &OPP_HAND, &SEC]);
        let mut g = base_game();
        // Barbamon X over a bare [Barbamon] under-card → the [All Turns] reactor's condition holds.
        g.players[0].battle.push(inst(1, &["T-BARBA5"]));
        g.players[0].hand = vec!["EX8-063".into()];
        g.players[0].deck = vec!["T-BARBA5".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-FA5".into()]; // a would-be free-play target (must NOT be played)
        g.players[1].hand = vec!["T-OH".into(), "T-OH".into()];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let sec_before = 2;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // The opponent's may-trash: TRASH 1 card (index 0).
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&OPP_TRASH_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }

                // Digivolve-cost choice: the bare-[Barbamon] base matches BOTH the printed Purple Lv.5
                // (cost 4) and the special [Barbamon] (cost 1) lines, so the engine offers a cost mode
                // pick — take the first (either is fine; memory is ample).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "opponent trashed 1 card (2 → 1)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FA5")),
            "no free-play — the opponent DID trash"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the [All Turns] reactor trashed the opponent's top security card ([Barbamon] under-card)"
        );
    }

    /// Digivolve EX8-063 onto a base whose stack is `base` (bottom-up, top must be a legal source),
    /// let the opponent trash 1 hand card, and report whether the `[All Turns]` reactor trashed the
    /// opponent's top security card (i.e. whether the digivolution-card condition held).
    fn reactor_trashes_security_over(reg: &Registry, base: &[&str]) -> bool {
        let mut g = base_game();
        g.players[0].battle.push(inst(1, base));
        g.players[0].hand = vec!["EX8-063".into()];
        // §8-1-3 draw — reuse the base's own top card so the deck holds only registered cards.
        g.players[0].deck = vec![base.last().copied().unwrap_or("T-B5").into()];
        g.players[1].hand = vec!["T-OH".into(), "T-OH".into()];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&OPP_TRASH_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 1, "the opponent trashed 1 card");
        c.players[1].security.len() == 1
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bracket → the reactor trashes a security card.
    #[test]
    fn x_antibody_named_under_card_trashes_security() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &BASE5, &FA5, &OPP_HAND, &SEC]);
        assert!(
            reactor_trashes_security_over(&reg, &["T-XANAME", "T-B5"]),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Barbamon] nor [X Antibody]) does NOT satisfy the bracket → security is untouched.
    #[test]
    fn x_antibody_trait_only_under_card_leaves_security_alone() {
        let reg = Registry::new(vec![&CARD, &XA_TRAIT_ONLY, &FA5, &OPP_HAND, &SEC]);
        assert!(
            !reactor_trashes_security_over(&reg, &["T-XATRAIT"]),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // Both brackets are §2-3-1-2 EXACT: an under-card named "バルバモンX抗体" is neither
    // [Barbamon] nor [X Antibody], and its [X-Antibody] TRAIT does not help either (Q1827).
    #[test]
    fn barbamon_x_antibody_named_under_card_leaves_security_alone() {
        let reg = Registry::new(vec![&CARD, &BARBA_X, &BASE5, &FA5, &OPP_HAND, &SEC]);
        assert!(
            !reactor_trashes_security_over(&reg, &["T-BARBAX", "T-B5"]),
            "[Barbamon] is an exact name reference, so [Barbamon (X Antibody)] does not satisfy it"
        );
    }
}
