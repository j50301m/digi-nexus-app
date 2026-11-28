//! EX11-016 PolarBearmon（ポーラーベアモン） — Digimon / Blue·Yellow / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Ice-Snow] trait: Cost 3.
//! [Effect]
//!   ＜Iceclad＞
//!   [On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then,
//!     you may place 1 of their Digimon with no digivolution cards as the top or bottom security card.
//! [Inherited Effect]
//!   [Your Turn] While your opponent has no Digimon with digivolution cards, this [Ice-Snow] trait
//!     Digimon gains ＜Piercing＞ and ＜Security A. +1＞.
//! [Security] (none)
//!
//! Q&A references: Q5802, Q6046.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_016::PLACE_WHERE;

use crate::decision::prompt::catalog::ex11_016::MODE_SEC_BOTTOM;

use crate::decision::prompt::catalog::ex11_016::MODE_SEC_TOP;

use crate::decision::prompt::catalog::ex11_016::PLACE_PICK;

use crate::decision::prompt::catalog::ex11_016::TRASH2;
/// Whether the opponent has any dv-card Digimon (EX8-023 helper).
fn opponent_has_evolved_digimon<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> bool {
    let registry = registry.read_registry();

    let opp = 1 - controller;
    game.battle(opp).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && digivolution_card_count(game, inst.iid()) >= 1
    })
}

/// `[On Play][When Digivolving]`: trash any 2 dv cards under the opponent's Digimon, then you may
/// place 1 of their Digimon with NO dv cards as the top or bottom security card.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let ops = trash_any_n_dv_under_opponent(ctx, 2, &TRASH2)?;
    if ops.is_empty() {
        // Nothing trashed: the placement is judged on the board as it stands.
        return then_place_a_bare_one(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_place_a_bare_one(ctx)
    }))
}

/// "Then, you may place 1 of their Digimon with no digivolution cards as the top or bottom security
/// card." — the pool is read on the POST-trash board (§15-8-3-7): a Digimon step 1 really emptied
/// qualifies, one whose trash was blocked keeps its cards and does not. Single optional "you may" →
/// labeled yes/no GATE, then a labeled iid pick, then a top/bottom mode pick.
fn then_place_a_bare_one(ctx: &Ctx) -> RunResult {
    let no_dv_targets = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if no_dv_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(no_dv_targets, 0, 1, &PLACE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let top = ctx.pick_mode_prompt(&[&MODE_SEC_TOP, &MODE_SEC_BOTTOM], &PLACE_WHERE)? == 0;
    // The opponent's OWN Digimon into the OPPONENT's own security (face down, §3-1-3-5).
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid: victim,
        top,
        face_up: false,
    }]))
}

/// Inherited `[Your Turn]`: while the opponent has no dv-card Digimon AND this Digimon carries
/// [Ice-Snow], grant ＜Piercing＞+＜Security A. +1＞.
fn ice_snow_grant_while_opp_has_no_dv_condition(pctx: &PersistentCtx) -> bool {
    // "this [Ice-Snow] trait Digimon" — the recipient (self_iid) must carry [Ice-Snow].
    let recipient_is_ice_snow = pctx
        .this_card()
        .is_some_and(|d| crate::card_query::catalog::ex11_016::TRAIT_EXACT_1.matches(&d));
    if !recipient_is_ice_snow {
        return false;
    }
    if opponent_has_evolved_digimon(pctx.game, pctx.registry, pctx.controller) {
        return false;
    }
    true
}

pub static CARD: CardDef = CardDef {
    number: "EX11-016",
    name: "ポーラーベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] Lv.4 w/[Ice-Snow] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Iceclad],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then, you may place 1 of their Digimon with no digivolution cards as the top or bottom security card.",
            "【登場時】【進化時】相手のデジモンの進化元を選んで2枚破棄する。その後、進化元を持たない相手のデジモン1体をセキュリティの上か下に置ける。",
            "【登場時】【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。之後，可將對方1隻未持有進化元的數碼寶貝放置在安全區的上面或下面。",
            "【登场时】【进化时】选择并丢弃对方数码宝贝的2张进化源。此后，可以将对方1只没有进化源的数码宝贝置于其安防区最上方或最下方。",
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
            condition: ice_snow_grant_while_opp_has_no_dv_condition,
            grants: &[
                Modifier::Keyword(Property::Piercing),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 2 dv cards from the opponent's Digimon, then place the (now no-dv) opponent
    // Digimon into the OPPONENT's own security. Drives the real Action end-to-end so the placed
    // opponent instance actually leaves the field and lands in the opponent's security.
    #[test]
    fn trashes_then_places_opponent_digimon_into_opp_security() {
        let reg = Registry::new(vec![&CARD, &SRC4, &UNDER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        // PolarBearmon on a Lv.4 [Ice-Snow] source (so it digivolves from the source).
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["EX11-016".into()];
        // Opponent Digimon with exactly 2 dv cards → trashing both leaves it at 0 dv cards.
        g.players[1].battle.push(inst(10, &["T-U", "T-U", "T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Trash: pick both of the opponent's dv cards.
                DecisionKind::ChooseCards { options, .. } => {
                    let pick: Vec<usize> = (0..options.len()).take(2).collect();
                    e.answer_choice(Answer::Indices(pick))
                }
                // The place-as-security iid pick.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(10)]))
                }
                // Top-or-bottom mode pick → top (0).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Any yes/no gate → yes.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent instance left the field.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon left the battle area"
        );
        // …and landed in the OPPONENT's security (its top card became a security card).
        assert!(
            c.players[1].security.iter().any(|s| s.card == "T-OPP"),
            "the opponent's Digimon landed in the opponent's security, sec={:?}",
            c.players[1].security
        );
    }

    // The same body off the [On Play] registration (effect index 0), reached by paying the printed
    // play cost from hand instead of digivolving.
    #[test]
    fn on_play_trashes_then_places_opponent_digimon_into_opp_security() {
        let reg = Registry::new(vec![&CARD, &SRC4, &UNDER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-016".into()];
        g.players[1].battle.push(inst(10, &["T-U", "T-U", "T-OPP"])); // exactly 2 dv cards
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // trash both dv cards
                Answer::Bool(true),          // the place-as-security gate
                Answer::Iids(vec![10]),      // the now-0-dv opponent Digimon
                Answer::Number(0),           // top of their security
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].security.last().map(|s| s.card.as_str()),
            Some("T-OPP"),
            "…and became the TOP card of the opponent's own security"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-U".to_string(), "T-U".to_string()],
            "its 2 digivolution cards were trashed first"
        );
        assert_eq!(c.memory, 10 - 7, "the printed play cost was paid");
    }

    // Inherited [Your Turn]: while the opponent has NO dv-card Digimon, an [Ice-Snow] carrier gains
    // ＜Piercing＞ + ＜Security A. +1＞. Revert-proof: an opponent WITH a dv-card Digimon closes the gate.
    #[test]
    fn inherited_grant_only_while_opp_has_no_dv() {
        let reg = Registry::new(vec![&CARD, &SRC4, &UNDER, &OPP]);
        let make = |opp_has_dv: bool| {
            let mut g = Game::new();
            g.turn = 0; // [Your Turn] = controller's turn (player 0)
            g.next_iid = 40;
            // Carrier: a top with [Ice-Snow] (the source SRC4) wearing a buried PolarBearmon.
            g.players[0].battle.push(inst(1, &["EX11-016", "T-S4"]));
            if opp_has_dv {
                g.players[1].battle.push(inst(10, &["T-U", "T-OPP"])); // 1 dv card
            } else {
                g.players[1].battle.push(inst(10, &["T-OPP"])); // no dv cards
            }
            g
        };
        let g = make(false);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no opp dv-card Digimon → ＜Piercing＞ granted"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        let g = make(true);
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "an opp dv-card Digimon closes the gate → no ＜Piercing＞"
        );
    }
}
