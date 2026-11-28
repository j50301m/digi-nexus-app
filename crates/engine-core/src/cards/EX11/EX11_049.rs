//! EX11-049 Punkmon（パンクモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play cost 5 / Champion / Virus /
//!   [Dark Dragon]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.3: Cost 3 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[Evil] trait: Cost 2
//! [Effect]
//!   [When Attacking] Trash 2 cards in your hand. Then, this Digimon may digivolve into a [Dark
//!     Dragon] or [Evil Dragon] trait Digimon card in the trash with the digivolution cost reduced
//!     by 2.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A:
//!   Q5903 — the [When Attacking] hand-trash may FEED the digivolve: a card trashed by this same
//!     effect IS a legal digivolve target ("Yes, you can digivolve into such a card"). The trashed
//!     hand cards append to the trash TAIL, so the digivolve into-candidate list is recomputed AFTER
//!     the trash op is scheduled — the just-trashed cards sit at the post-trash trash indices.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_049::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_049::TRASH_TWO_PICK;

/// A [Dark Dragon]/[Evil Dragon]-trait Digimon card (the digivolve into-candidate).
fn dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex11_049::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex11_049::TRAIT_EXACT_2.matches(&d))
}

/// `[When Attacking]`: trash 2 hand cards (mandatory, sequential), then this Digimon may digivolve
/// into a [Dark Dragon]/[Evil Dragon] Digimon card in the trash at cost −2 (Q5903: a just-trashed
/// card is a legal target).
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let digivolve = move |ctx: &Ctx| -> RunResult {
        // The post-trash board includes cards selected by this effect.
        let cands: Vec<usize> = ctx.effect_digivolve_candidates(
            &me,
            CardZone::Trash,
            &crate::effect_evolution::catalog::ex11_049::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &dark_or_evil_dragon,
        );
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&trash_index) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&i| cands.get(i))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: p,
            target: me,
            trash_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex11_049::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    };
    let want = ctx.game.own_hand().len().min(2);
    let trash = if want > 0 {
        let idxs = ctx.pick_zone_cards_for_prompt(
            p,
            p,
            CardZone::Hand,
            CardFilter::any(),
            want as u8,
            want as u8,
            &TRASH_TWO_PICK,
        )?;
        (!idxs.is_empty()).then_some(Op::TrashFromHand {
            player: p,
            indices: idxs,
        })
    } else {
        None
    };
    match trash {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |ctx, _| {
            digivolve(ctx)
        })),
        None => digivolve(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX11-049",
    name: "パンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Purple·Red Lv.3 line = two single-colour OR lines (cost 3).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Evil] trait: Cost 2 (trait+level gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["小悪魔型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash 2 cards in your hand. Then, this Digimon may digivolve into a [Dark Dragon] or [Evil Dragon] trait Digimon card in the trash with the digivolution cost reduced by 2.",
            "【アタック時】自分の手札2枚を破棄する。その後、このデジモンをトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに支払う進化コスト-2で進化できる。",
            "【攻擊時】廢除我方手牌2張。之後，此數碼寶貝可以耗費進化消耗值-2進化成廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡。",
            "【攻击时】丢弃我方的2张手牌。此后，可以将此数码宝贝以需支付的进化费用-2进化成废弃区中拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +2000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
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
    // A [Dark Dragon] Lv.5 whose printed line accepts a Lv.4 purple host (cost 4) — the trash
    // digivolve target.
    static DD5: CardDef = CardDef {
        number: "T-DD5",
        name: "DarkDragon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A SECOND [Dark Dragon] on the same line — so the trash digivolve is a real choice between two
    // just-trashed cards, the only shape in which the landing-slot prediction can name the wrong one.
    static DD5B: CardDef = CardDef {
        number: "T-DD5B",
        name: "DarkDragon5Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Punkmon's inherited +2000 box is live when buried.
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The board both [When Attacking] tests share: Punkmon attacking into a security stack.
    fn base(trash: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-049"]));
        g.players[0].hand = vec!["T-FOD".into(), "T-FOD".into()];
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g.players[0].deck = vec!["T-FOD".into()]; // the digivolve's §8-1-3 bonus draw
        g.players[1].security = vec!["T-FOD".into()]; // so the check doesn't end the game
        g
    }

    // [When Attacking]: trash 2 hand cards, then digivolve into the trash [Dark Dragon] at cost −2.
    #[test]
    fn trashes_two_then_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &FODDER, &DD5, &TOP5]);
        let mut e = Engine::new(base(&["T-DD5"]), &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0, 1]), // the two hand cards to trash
                Answer::Bool(true),          // the "may digivolve" gate
                Answer::Indices(vec![0]),    // the sole [Dark Dragon] in the trash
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
            Some("T-DD5"),
            "Punkmon digivolved into the trash [Dark Dragon] mid-attack"
        );
        // Both hand cards were trashed; the one card left is the digivolution's §8-1-3 bonus draw.
        assert_eq!(c.players[0].trash.len(), 2);
        assert_eq!(c.players[0].hand.len(), 1);
        assert_eq!(c.memory, 6, "printed 4 reduced by 2");
    }

    // Q5903 with TWO just-trashed candidates: the player digivolves into the card they picked.
    // `Op::TrashFromHand` removes high→low, so the predicted landing slots have to be built in that
    // order; any other order swaps the two candidates' identities and the `trash_index` in the op
    // names the other card. Asserting against the card the DECISION offered (not a hard-coded
    // number) is what makes this sensitive — the swap keeps both cards legal targets, so a test
    // that only asserted "digivolved into a [Dark Dragon]" would stay green.
    // REVERT-PROOF: drop the descending sort and this test fails — six of the eight combinations
    // below digivolve into the card the player did not pick. (The two that answer `[2, 1]` survive
    // that particular mutation, because an already-descending answer needs no sorting; they are the
    // two that catch the `reverse()` mutation instead. Between them every combination is covered by
    // one or the other.)
    fn digivolves_into_the_picked_card(hand: &[&str], trash: &[usize], pick: usize) {
        let reg = Registry::new(vec![&CARD, &FODDER, &DD5, &DD5B, &TOP5]);
        let mut g = base(&[]);
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(trash.to_vec()), // which hand cards to trash
                Answer::Bool(true),              // the "may digivolve" gate
                Answer::Indices(vec![pick]),     // which just-trashed [Dark Dragon]
            ],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    offered.push(options.clone());
                }
            },
        );
        let digivolve_pick = offered
            .get(1)
            .expect("the hand trash, then the digivolve pick");
        assert_eq!(
            digivolve_pick.len(),
            2,
            "both just-trashed [Dark Dragon]s are Q5903 candidates: {digivolve_pick:?}"
        );
        let picked = digivolve_pick[pick].clone();
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top()),
            Some(&picked),
            "hand {hand:?}, trashed {trash:?}, picked option {pick} ({picked})"
        );
    }

    #[test]
    fn digivolves_into_the_card_the_player_picked() {
        // Two in hand, both trashed — so the chosen indices are unavoidably ascending.
        for hand in [["T-DD5", "T-DD5B"], ["T-DD5B", "T-DD5"]] {
            for pick in 0..2 {
                digivolves_into_the_picked_card(&hand, &[0, 1], pick);
            }
        }
        // Three in hand, two chosen. `Answer::Indices` carries no ordering guarantee, so the
        // handler must SORT rather than trust the order it was handed: the `[2, 1]` pair is the
        // only shape that separates "sort descending" from "reverse whatever arrived", and every
        // case above is blind to that difference. (`[1, 2]` earns its place separately — it is the
        // first coverage of leaving a hand card untrashed at all.)
        for trash in [[1, 2], [2, 1]] {
            for pick in 0..2 {
                digivolves_into_the_picked_card(&["T-FOD", "T-DD5", "T-DD5B"], &trash, pick);
            }
        }
    }

    // Inherited [Your Turn] +2000 DP — live only on the controller's turn.
    #[test]
    fn inherited_plus_2000_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &FODDER, &DD5, &TOP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-049", "T-TOP5"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 2000);
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000);
    }
}
