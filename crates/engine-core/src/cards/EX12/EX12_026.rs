//! EX12-026 Shellmon（シェルモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Mollusk]/[Shambala]/[TB]. (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's
//!     Digimon. Then, 1 of their Digimon with 1 or fewer digivolution cards can't attack or
//!     block until their turn ends.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Security] (none)
//! Q&A:
//!   Q6753 — the "can't attack or block" is GIVEN to a Digimon that has ≤1 digivolution cards at
//!     targeting time and STAYS on it even if its digivolution cards later increase (an instance
//!     buff is inherently sticky — regression-tested below).
//!
//! - inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
//!
//! References: §15-8-3-7, §4-23.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_026::RESTRICT_PICK;
use crate::decision::prompt::catalog::ex12_026::TRASH_TARGET_PICK;

/// `[On Play][When Digivolving]`: trash the bottom 2 digivolution cards of 1 opponent Digimon;
/// then 1 of their ≤1-digivolution-card Digimon can't attack or block until their turn ends.
fn trash_bottom_then_restrict(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(2),
        }],
        |ctx, _applied| then_restrict_a_thin_one(ctx),
    ))
}

/// "Then, 1 of their Digimon with 1 or fewer digivolution cards can't attack or block until the end
/// of their turn." — the counts are read on the board AFTER the trash (§15-8-3-7): a target the
/// trash really thinned qualifies, one whose trash was blocked keeps its cards and does not.
fn then_restrict_a_thin_one(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(1));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(pick) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // Q6753: the restriction is granted now and stays even if the Digimon's digivolution cards
    // later increase (a per-instance buff).
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: pick.clone(),
            restriction: Restriction::Attack,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid: pick,
            restriction: Restriction::Block,
            duration,
        },
    ]))
}

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-026",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.3 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            level: Some(3),
            traits: &["シャンバラ"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    // (Rule) Trait: Has [Aquatic] Type (§4-23).
    rule_traits: &["水棲型"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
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
                "[On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon with 1 or fewer digivolution cards can't attack or block until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体の進化元を下から2枚破棄する。その後、相手のターン終了まで、進化元が1枚以下の相手のデジモン1体はアタック/ブロックできない。",
                "【登場時】【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻進化元卡在1張以下的數碼寶貝無法攻擊/格擋。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最下方的2张进化源。此后，直到对方的回合结束为止，对方1只进化源张数不多于1张的数码宝贝无法进行攻击/阻挡。",
            ),
        },
    ],
    effects: &[
        // The single printed box fires on BOTH windows — register the same handler twice.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_bottom_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_bottom_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Topmon",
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    fn has_restrict(i: &Instance, r: Restriction) -> bool {
        i.buffs().iter().any(|b| {
            matches!(b.kind, BuffKind::Restrict(x) if x == r)
                && matches!(b.duration, crate::DurationData::UntilNextTurn)
        })
    }

    #[test]
    fn rule_trait_aquatic() {
        assert!(CARD.rule_traits.contains(&"水棲型"));
        assert!(
            test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) type joins the effective traits"
        );
    }

    // [On Play]: trashes the bottom 2 of a 2-digivolution-card stack, and the SAME Digimon (now
    // 0 digivolution cards — the Q6753 targeting-time read is post-trash) gets both restrictions
    // until their turn ends.
    #[test]
    fn on_play_trashes_bottom_two_then_restricts() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &FILL]);
        let mut g = base_game();
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L3", "T-L4"])); // 2 digivolution cards
        g.players[0].hand = vec!["EX12-026".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10])); // trash target, then the restrict target
        }
        let c = e.committed();
        let hit = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            hit.stack(),
            vec!["T-L4".to_string()],
            "bottom 2 digivolution cards trashed"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-L3").count(),
            2,
            "both landed in the owner's trash"
        );
        assert!(
            has_restrict(hit, Restriction::Attack),
            "can't attack until their turn ends"
        );
        assert!(
            has_restrict(hit, Restriction::Block),
            "can't block until their turn ends"
        );
    }

    // The "Then" pick predicts POST-trash counts: an untouched 2-digivolution-card bystander is
    // NOT a legal restrict target, while the just-emptied trash target is.
    #[test]
    fn restrict_pick_excludes_bystander_with_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &FILL]);
        let mut g = base_game();
        g.players[1].battle.push(inst(10, &["T-L4"])); // 0 digivolution cards — the trash target
        g.players[1]
            .battle
            .push(inst(11, &["T-L3", "T-L3", "T-L4"])); // 2 dv cards, untouched
        g.players[0].hand = vec!["EX12-026".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // Both pauses accept iid 10: the trash-target pick, then the restrict pick whose
            // only candidate is iid 10 (iid 11 predicts 2 > 1 digivolution cards).
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        let bystander = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("bystander");
        assert_eq!(bystander.stack().len(), 3, "untouched");
        assert!(
            bystander.buffs().is_empty(),
            "the 2-dv bystander was never restrictable"
        );
        let hit = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert!(has_restrict(hit, Restriction::Attack) && has_restrict(hit, Restriction::Block));
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card trashes the bottom 2 digivolution cards of 1 opponent Digimon
    // then restricts it.
    #[test]
    fn when_digivolving_trashes_bottom_two_then_restricts() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-FILL"])); // Blue Lv.3 — matches the digivolve req
        g.players[0].hand = vec!["EX12-026".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L3", "T-L4"])); // 2 digivolution cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10])); // trash target, then the restrict target
        }
        let c = e.committed();
        let hit = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            hit.stack(),
            vec!["T-L4".to_string()],
            "bottom 2 digivolution cards trashed"
        );
        assert!(
            has_restrict(hit, Restriction::Attack),
            "can't attack until their turn ends"
        );
        assert!(
            has_restrict(hit, Restriction::Block),
            "can't block until their turn ends"
        );
    }

    // Box coverage: inherited [When Attacking][Once Per Turn] (effect[2]) — attacking
    // with hand ≤ 7 draws 1.
    #[test]
    fn inherited_draws_on_attack_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-026", "T-FILL"])); // buried → inherited box live
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the inherited ＜Draw 1＞ added a card to hand"
        );
    }

    // Q6753 (enforcement half): on the opponent's turn the restricted Digimon can't attack even
    // though its digivolution cards INCREASED past 1 after the restriction was given.
    #[test]
    fn q6753_restriction_sticks_as_digivolution_cards_increase() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &FILL]);
        let mut g = base_game();
        g.turn = 1; // the opponent's turn ("until their turn ends" is live)
        g.turn_count = 4;
        g.memory = -3; // p0-axis: the memory sits on p1's side on p1's turn
        let mut restricted = inst(10, &["T-L3", "T-L3", "T-L4"]); // dv cards grew back to 2
        restricted.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Attack),
            crate::DurationData::ThisTurn,
        ));
        restricted.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Block),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(restricted);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "no security check — the attack never happened"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the restricted Digimon never declared the attack"
        );
    }
}
