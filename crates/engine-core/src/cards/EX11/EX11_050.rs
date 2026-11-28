//! EX11-050 Loudmon（ラウドモン） — Digimon / Purple·Red / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Cyborg]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.4: Cost 4 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Dark Dragon]/[Evil Dragon] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Trash 2 cards in your hand. Then, delete 1 of your opponent's
//!     Digimon with as much or less DP as 1 of your [Dark Dragon] or [Evil Dragon] trait Digimon.
//!   [All Turns] While you have 4 or fewer cards in your hand, all of your [Dark Dragon] or [Evil
//!     Dragon] trait Digimon gain ＜Scapegoat＞.
//!   (Rule) Trait: Has [Dark Dragon] Type.
//! [Inherited Effect]
//!   [Your Turn] While you have 4 or fewer cards in your hand, all of your Digimon with the [Dark
//!     Dragon] or [Evil Dragon] trait gain ＜Security A. +1＞.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_050::CAP_PICK;
use crate::decision::prompt::catalog::ex11_050::DELETE_PICK;
use crate::decision::prompt::catalog::ex11_050::TRASH_TWO_PICK;

/// A Digimon with the [Dark Dragon] or [Evil Dragon] trait (the ＜Scapegoat＞/SecA recipient + the DP
/// cap source).
fn dark_or_evil_dragon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_050::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_050::TRAIT_EXACT_2.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: trash 2 hand cards (mandatory, sequential), then delete 1
/// opponent Digimon with DP ≤ 1 of YOUR [Dark Dragon]/[Evil Dragon] Digimon (you pick the cap).
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let delete = |ctx: &Ctx| -> RunResult {
        // Pick the cap from the board after the mandatory trash.
        let cap_cands: Vec<Iid> = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| dark_or_evil_dragon(&d))
            })
            .collect();
        let Some(cap_iid) = (match cap_cands.as_slice() {
            [] => None,
            [iid] => Some(iid.clone()),
            _ => ctx
                .pick_from_iids_prompt(cap_cands, 1, 1, &CAP_PICK)?
                .first()
                .cloned(),
        }) else {
            return Ok(Outcome::Nothing);
        };
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(ctx.game.dp(ctx.registry, &cap_iid)),
                false,
                &DELETE_PICK,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        )
    };
    let hand_len = ctx.game.own_hand().len();
    let want = hand_len.min(2) as u8;
    if want > 0 {
        let idxs = ctx.pick_zone_cards_for_prompt(
            p,
            p,
            CardZone::Hand,
            CardFilter::any(),
            want,
            want,
            &TRASH_TWO_PICK,
        )?;
        if !idxs.is_empty() {
            return Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: p,
                    indices: idxs,
                }],
                move |ctx, _| delete(ctx),
            ));
        }
    }
    delete(ctx)
}
pub static CARD: CardDef = CardDef {
    number: "EX11-050",
    name: "ラウドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Purple·Red Lv.4 line = two single-colour OR lines (cost 4).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dark Dragon]/[Evil Dragon] trait: Cost 3 — "/" OR
        // → two trait lines (colour-agnostic).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    rule_traits: &["魔竜型"],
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
            "[On Play] [When Digivolving] Trash 2 cards in your hand. Then, delete 1 of your opponent’s Digimon with as much or less DP as 1 of your [Dark Dragon] or [Evil Dragon] trait Digimon.",
            "【登場時】【進化時】自分の手札2枚を破棄する。その後、特徴に「魔竜型」/「邪竜型」を持つ自分のデジモン1体のDP以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】廢除我方手牌2張。之後，消滅對方1隻DP值低於等於我方1隻擁有「魔龍型」/「邪龍型」特徵的數碼寶貝的數碼寶貝。",
            "【登场时】【进化时】丢弃我方的2张手牌。此后，消灭对方1只DP不高于我方1只拥有“魔龙型”/“邪龙型”特征的数码宝贝DP的数码宝贝。",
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
    ],
    persistent: &[
        // [All Turns] While your hand ≤4, all your [Dark Dragon]/[Evil Dragon] Digimon gain ＜Scapegoat＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|d| dark_or_evil_dragon(d)),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |pctx| pctx.game.hand_len(pctx.controller) <= 4,
                grants: &[Modifier::Keyword(Property::Scapegoat)],
            },
        },
        // [Inherited][Your Turn] While your hand ≤4, all your [Dark Dragon]/[Evil Dragon] Digimon gain
        // ＜Security A. +1＞.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourMatching(|d| dark_or_evil_dragon(d)),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |pctx| pctx.game.hand_len(pctx.controller) <= 4,
                grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // Your [Dark Dragon] Digimon, DP 6000 — the deletion cap source + a Scapegoat/SecA recipient.
    static DD: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A ≤6000 DP opponent Digimon (deletable when DD is the cap).
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A >6000 DP opponent Digimon (never a target when DD (6000) is the cap).
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A non-dragon Digimon of yours (control: never gains ＜Scapegoat＞/SecA).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &FODDER, &DD, &SMALL, &BIG, &PLAIN])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-FOD".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    // [On Play]: trash 2 hand cards, then delete an opponent Digimon within the DP of the [Dark
    // Dragon] you chose as the cap (T-DD, 6000) — the 12000 one is never a candidate.
    #[test]
    fn on_play_trashes_two_then_deletes_within_dragon_dp() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].battle.push(inst(2, &["T-DD"])); // your [Dark Dragon], DP 6000
        g.players[0].hand = vec![
            "EX11-050".into(),
            "T-FOD".into(),
            "T-FOD".into(),
            "T-FOD".into(),
        ];
        g.players[1].battle.push(inst(20, &["T-SM"])); // 5000 ≤ 6000
        g.players[1].battle.push(inst(21, &["T-BG"])); // 12000 > 6000
        let mut e = Engine::new(g, &reg);
        let mut saw_fresh_cap = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_fresh_cap = true;
                    assert_eq!(
                        e.game().players[0].trash.len(),
                        2,
                        "the cap and delete choices see the committed hand trash"
                    );
                    e.answer_choice(Answer::Iids(vec![if options.contains(&2) {
                        2
                    } else {
                        20
                    }]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_fresh_cap, "the post-trash cap choice was reached");
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "two of the three were trashed");
        assert_eq!(c.players[0].trash.len(), 2);
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 20),
            "the 5000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 12000 one is above the cap"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // Picking the OTHER cap (Loudmon itself, 7000) is the same board with a different answer, and
    // makes the 12000 opponent no more deletable — the cap really is the chosen Digimon's DP.
    #[test]
    fn on_play_cap_is_the_chosen_digimon_dp() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(2, &["T-DD"]));
        g.players[0].hand = vec!["EX11-050".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[1].battle.push(inst(21, &["T-BG"])); // 12000 — above BOTH caps
        let mut e = Engine::new(g, &reg);
        let played = 60; // `next_iid`
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1]), Answer::Iids(vec![played])],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "nothing is within 7000, so no delete pick is even raised"
        );
        assert!(c.players[0].hand.is_empty());
    }

    // The same body on the [When Digivolving] side, entered through the cheaper [Dark Dragon] line.
    #[test]
    fn when_digivolving_trashes_two_then_deletes() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-DD"]));
        g.players[0].hand = vec!["EX11-050".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[1].battle.push(inst(20, &["T-SM"]));
        g.players[1].battle.push(inst(21, &["T-BG"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // A purple Lv.4 [Dark Dragon] base fits both the colour line (4) and the trait line
                // (3), so the cost question comes before any card-effect question.
                Answer::Number(0),
                Answer::Indices(vec![0, 1]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 2, "two hand cards were trashed");
        assert!(c.players[1].battle.iter().all(|i| i.iid != 20));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 21));
        assert_eq!(c.memory, 9 - 3, "the cheaper [Dark Dragon] line");
    }

    // The two boxes live at DIFFERENT stack positions: the [All Turns] ＜Scapegoat＞ is a Loudmon TOP-box
    // effect (only active while Loudmon is the top card), while the [Your Turn] SecA is Loudmon's
    // INHERITED box (only active while Loudmon is a buried digivolution card). BOTH are board-wide
    // (`Scope::YourMatching`) auras, so we put ONE Loudmon on top (iid 1, its ＜Scapegoat＞ aura live) and
    // ONE Loudmon buried under a [Dark Dragon] top (iid 3, its SecA aura live). iid 1 — a [Dark Dragon]
    // itself (Loudmon's `(Rule)` trait) — then receives BOTH board-wide auras.
    #[test]
    fn scapegoat_and_seca_gated_auras() {
        let reg = Registry::new(vec![&CARD, &DD, &PLAIN, &FODDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-050"])); // Loudmon on TOP → its [All Turns] Scapegoat aura is live
        g.players[0].battle.push(inst(2, &["T-PL"])); // a non-dragon control
        g.players[0].battle.push(inst(3, &["EX11-050", "T-DD"])); // Loudmon BURIED → its inherited SecA aura is live
        g.players[0].hand = vec!["T-FOD".into()]; // hand = 1 (≤4)
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "the [Dark Dragon] carrier gains ＜Scapegoat＞ with hand ≤4"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "and ＜Security A. +1＞ on your turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Scapegoat),
            "a non-dragon does NOT gain ＜Scapegoat＞"
        );
        // Hand > 4 → both auras off.
        g.players[0].hand = vec!["T-FOD".into(); 5];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "hand > 4 → ＜Scapegoat＞ off"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "hand > 4 → SecA off"
        );
        // On the opponent's turn: ＜Scapegoat＞ ([All Turns]) stays, SecA ([Your Turn]) turns off.
        g.players[0].hand = vec!["T-FOD".into()];
        g.turn = 1;
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "＜Scapegoat＞ is [All Turns]"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "SecA is [Your Turn] only"
        );
    }
}
