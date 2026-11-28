//! EX11-030 ForgeBeemon（フォージビーモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Cyborg]/[X Antibody]/[Royal Base]/[LIBERATOR]. (Rule) Trait: Has [Insectoid] Type.
//! Digivolve: Green·Black Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Royal Base] trait: Cost 2.
//! [Effect]
//!   {Security} [Opponent's Turn] All of your [Royal Base] trait Digimon gain ＜Reboot＞.
//!   [On Play] [When Digivolving] Add your top face-down security card to the hand. Then, you may
//!     place 1 [Royal Base] trait Digimon card from your hand face up as the bottom security card.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5833, Q5834, Q5835, Q5836.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_030::PLACE_PICK;

/// "All of your [Royal Base] trait Digimon" — the {Security} ＜Reboot＞ recipients.
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex11_030::TRAIT_EXACT_1.matches(&d)
}

/// "1 [Royal Base] trait Digimon card" — the security-placement candidate (a hand card).
fn rb_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex11_030::TRAIT_EXACT_1.matches(&d)
}
/// The topmost FACE-DOWN security card's index (`security` is stored bottom→top, tail = top).
fn top_facedown_security_index(ctx: &Ctx, player: Pid) -> Option<usize> {
    ctx.game.top_face_down_security(player)
}

/// The "Then" half: place 1 [Royal Base] Digimon card from the hand face up as the bottom
/// security card, off the hand the add produced (§15-1-6).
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

/// `[On Play]`/`[When Digivolving]`: add the top face-down security card to hand, then optionally
/// place 1 [Royal Base] Digimon card from the hand face up as the bottom security card.
fn add_security_then_place_rb(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Add your top face-down security card to the hand." — unconditional (no card = no-op add).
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
    number: "EX11-030",
    name: "フォージビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24: the printed Green·Black Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Royal Base] trait: Cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Add your top face-down security card to the hand. Then, you may place 1 [Royal Base] trait Digimon card from your hand face up as the bottom security card.",
            "【登場時】【進化時】自分の裏向きのセキュリティを上から1枚手札に加える。その後、自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。",
            "【登場時】【進化時】從我方安全區最上面將1張背面朝上的卡片加入手牌。之後，從我方手牌中，可將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面。",
            "【登场时】【进化时】将我方安防区最上方1张正面朝下的安防卡牌加入手牌。此后，可以从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方。",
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
                run: |ctx| add_security_then_place_rb(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_security_then_place_rb(ctx),
            },
        ),
    ],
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

    // {Security} on the OPPONENT's turn: p0's [Royal Base] Digimon gains ＜Reboot＞ while ForgeBeemon
    // lies FACE UP in p0's security; off on p0's own turn.
    #[test]
    fn security_grants_reboot_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].security = vec![SecCard::up("EX11-030".into())];
        g.turn = 1;
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "＜Reboot＞ on opp turn"
        );
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "aura off on own turn"
        );
    }

    // A plain Green Lv.3 body — matches only the printed Green line (cost 3), so no line choice.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same add-then-place body off the digivolve
    // registration. The §8-1-3 draw lands a non-[Royal Base] filler, so the place pick still has
    // exactly one candidate.
    #[test]
    fn when_digivolving_adds_security_then_places_rb_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &SEC, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["EX11-030".into(), "T-RB".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3]; // §8-1-3 draw — never a [Royal Base] card
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),       // the "you may place" gate
                Answer::Indices(vec![0]), // T-RB, the only [Royal Base] card in hand
            ],
        );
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
        assert!(bottom.faceup, "placed FACE UP (Q5833)");
        assert_eq!(c.memory, 6 - 3, "the Green Lv.3 line cost 3");
    }

    // [On Play]: add the top FACE-DOWN security card to hand, then place a [Royal Base] hand Digimon
    // face up as the BOTTOM security card.
    #[test]
    fn on_play_adds_security_then_places_rb_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Play ForgeBeemon from hand (idx 0); hand also holds the [Royal Base] place candidate.
        g.players[0].hand = vec!["EX11-030".into(), "T-RB".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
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
            c.players[0].hand.iter().any(|h| h == "T-SEC"),
            "top face-down security added to hand"
        );
        let bottom = c.players[0].security.first().expect("a security card");
        assert_eq!(
            bottom.card, "T-RB",
            "the [Royal Base] hand card is now the BOTTOM security card"
        );
        assert!(bottom.faceup, "placed FACE UP (Q5833)");
    }

    // Inherited [All Turns]: +1000 DP to the top wearing a buried ForgeBeemon.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-030", "T-TOP6"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "inherited +1000 DP"
        );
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
            Some("EX11-030".into()),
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
