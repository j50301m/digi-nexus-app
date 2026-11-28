//! EX11-025 FunBeemon（ファンビーモン） — Digimon / Green·Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Insectoid]/[X Antibody]/[Royal Base]/[LIBERATOR].
//! Digivolve: Green·Black Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Royal Base] trait: Cost 0.
//! [Effect]
//!   {Security} [Opponent's Turn] All of your [Royal Base] trait Digimon gain ＜Reboot＞.
//!   [Start of Your Main Phase] Add your top face-down security card to the hand. Then, you may
//!     place 1 [Royal Base] trait Digimon card from your hand face up as the bottom security card.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5812, Q5813, Q5814, Q5815.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_025::PLACE_PICK;

/// "All of your [Royal Base] trait Digimon" — the {Security} ＜Reboot＞ recipients.
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex11_025::TRAIT_EXACT_1.matches(&d)
}

/// "1 [Royal Base] trait Digimon card" — the security-placement candidate (a hand card).
fn rb_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex11_025::TRAIT_EXACT_1.matches(&d)
}
/// The topmost FACE-DOWN security card's index (`security` is stored bottom→top, tail = top).
/// `None` when the stack is empty or has no face-down card.
fn top_facedown_security_index(ctx: &Ctx, player: Pid) -> Option<usize> {
    ctx.game.top_face_down_security(player)
}

/// The "Then" half: place 1 [Royal Base] Digimon card from the hand face up as the bottom
/// security card. Reads the hand the add produced (§15-1-6 — the second process resolves on the
/// board the first one left).
fn place_rb_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(rb_digimon_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "you may place 1 …" — labeled yes/no gate, skipped when no candidate.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index,
            bottom: true,
            face_up: true,
        },
    ]))
}

/// `[Start of Your Main Phase]`: add the top face-down security card to hand, then optionally place
/// 1 [Royal Base] Digimon card from the hand face up as the bottom security card.
fn add_security_then_place_rb(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Add your top face-down security card to the hand." — unconditional; no face-down card = the
    // add does nothing, and the "Then" place runs straight off the current hand.
    let Some(idx) = top_facedown_security_index(ctx, p) else {
        return place_rb_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![idx],
        }],
        |ctx, _applied| place_rb_from_hand(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-025",
    name: "ファンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Green·Black Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Royal Base] trait: Cost 0 (no colour gate).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] Add your top face-down security card to the hand. Then, you may place 1 [Royal Base] trait Digimon card from your hand face up as the bottom security card.",
            "【自分のメインフェイズ開始時】自分の裏向きのセキュリティを上から1枚手札に加える。その後、自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。",
            "【我方主要階段開始時】從我方安全區最上面將1張背面朝上的卡片加入手牌。之後，從我方手牌中，可將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面。",
            "【我方的主要阶段开始时】将我方安防区最上方1张正面朝下的卡牌加入手牌。此后，可以从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| add_security_then_place_rb(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(rb_field_digimon),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Reboot)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Base] Digimon that receives the {Security} ＜Reboot＞ grant.
    static RB_DIGI: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphen trait"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ローヤルベース")
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 0)
        );
    }

    // {Security} on the OPPONENT's turn: while FunBeemon lies face up in p0's security, p0's [Royal
    // Base] Digimon has ＜Reboot＞. On p0's OWN turn the aura is off (`TurnScope::OpponentTurn`).
    #[test]
    fn security_grants_reboot_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].security = vec![SecCard::up("EX11-025".into())];
        // Opponent's turn (turn = 1): p0's [Royal Base] Digimon has ＜Reboot＞.
        g.turn = 1;
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "{{Security}} grants ＜Reboot＞ on opp turn"
        );
        // p0's own turn (turn = 0): the aura is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "aura off on own turn"
        );
    }

    // [Start of Your Main Phase]: add the top FACE-DOWN security card to hand, then place a [Royal
    // Base] hand Digimon face up as the bottom security card.
    #[test]
    fn start_of_main_adds_security_then_places_rb_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // advancing to Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-025"]));
        g.players[0].hand = vec!["T-RB".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        g.players[0].deck = vec!["T-RB".into(); 3]; // the §6-3-1 Draw phase pulls from a non-empty deck
        let mut e = Engine::new(g, &reg);
        // Advance Unsuspend → Draw → Breeding → Main; the [Start of Your Main Phase] box fires on the
        // Breeding → Main step. Each `AdvancePhase` moves exactly ONE phase, so keep issuing it until the
        // effect pauses for a decision (then answer) or the turn reaches Main.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while guard < 12 {
            guard += 1;
            r = match r {
                StepResult::AwaitDecision => {
                    match e.decision().expect("d").kind.selection_kind().clone() {
                        DecisionKind::ChooseCards { .. } => {
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        _ => e.answer_choice(Answer::Bool(true)),
                    }
                }
                StepResult::Idle if e.committed().phase != Phase::Main => {
                    e.act(Action::AdvancePhase)
                }
                StepResult::Idle => break,
                StepResult::Failed(f) => panic!("the engine abandoned the step: {f:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-SEC"),
            "the top face-down security card was added to hand"
        );
        let bottom = c.players[0].security.first().expect("a security card");
        assert_eq!(
            bottom.card, "T-RB",
            "the [Royal Base] hand card is now the BOTTOM security card"
        );
        assert!(bottom.faceup, "placed FACE UP (Q5812)");
    }

    // Inherited [All Turns]: +1000 DP to the top wearing a buried FunBeemon.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-025", "T-TOP6"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "inherited +1000 DP"
        );
    }

    // A non-[Royal Base] Digimon is NOT granted ＜Reboot＞ (filter is trait-scoped).
    #[test]
    fn non_royal_base_gets_no_reboot() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        g.players[0].security = vec![SecCard::up("EX11-025".into())];
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the place list is read off the hand the add PRODUCED. A
    // qualifying card sitting face down in security is not a candidate before it moves.
    #[test]
    fn the_place_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-RB".into())];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-025".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            add_security_then_place_rb(&ctx).expect("no pause")
        else {
            panic!("expected the two-step add-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "on the pre-move board the hand is empty — the face-down security card is no candidate"
        );
    }
}
