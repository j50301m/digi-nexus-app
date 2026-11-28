//! EX7-053 Eyesmon: Scatter Mode（アイズモン：スキャッターモード） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, Virus,
//!   [Dark Dragon].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] Trash 1 card in your hand. Then, you may return 1 Digimon card with the [Evil],
//!     [Dark Dragon] or [Evil Dragon] trait from your trash to the hand.
//! [Inherited] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_053::RETURN_PICK;
use crate::decision::prompt::catalog::ex7_053::TRASH_PICK;

/// A Digimon card with the [Evil], [Dark Dragon] or [Evil Dragon] trait — the return target.
fn evil_or_dragon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex7_053::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_053::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex7_053::TRAIT_EXACT_3.matches(&d))
}

/// `[On Play]`: trash 1 hand card, then optionally return 1 [Evil]/[Dark Dragon]/[Evil Dragon]
/// Digimon card from the trash (the just-trashed card included).
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) Trash 1 card in your hand (mandatory; only when the hand is non-empty).
    if ctx.game.own_hand().is_empty() {
        // Nothing to trash: the return is judged on the trash as it stands.
        return then_return_from_trash(ctx);
    }
    let idxs =
        ctx.pick_zone_cards_for_prompt(p, p, CardZone::Hand, CardFilter::any(), 1, 1, &TRASH_PICK)?;
    let Some(&hi) = idxs.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: vec![hi],
        }],
        |ctx, _applied| then_return_from_trash(ctx),
    ))
}

/// "Then, you may return 1 Digimon card with the [Evil], [Dark Dragon] or [Evil Dragon] trait from
/// your trash to the hand." — read over the trash AS IT THEN STANDS (§15-8-3-7), so the card step 1
/// just trashed is an ordinary candidate at its real index.
fn then_return_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(evil_or_dragon_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let labels: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(idx, _)) = ctx
        .pick_from_cards_prompt(labels, 0, 1, &RETURN_PICK)?
        .first()
        .and_then(|&sel| cands.get(sel))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-053",
    name: "アイズモン：スキャッターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Trash 1 card in your hand. Then, you may return 1 Digimon card with the [Evil], [Dark Dragon] or [Evil Dragon] trait from your trash to the hand.",
            "【登場時】自分の手札1枚を破棄する。その後、自分のトラッシュから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つデジモンカード1枚を手札に戻せる。",
            "【登場時】廢除我方手牌1張。之後，從我方廢卡區中，可將1張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的數碼寶貝卡放回手牌。",
            "【登场时】丢弃我方的1张手牌。此后，可以从我方的废弃区中，将1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    // Inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Dragon] Digimon in the trash (the return target).
    static DDMON: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A fodder card to trash from hand (not a valid return target).
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.4 top for the inherited ＜Retaliation＞ test.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: trash the fodder from hand, then return the [Dark Dragon] Digimon from trash.
    #[test]
    fn on_play_trashes_then_returns_dark_dragon() {
        let reg = Registry::new(vec![&CARD, &DDMON, &FODDER]);
        let mut g = base_game();
        g.memory = 8; // above the play cost of 4
        g.players[0].hand = vec!["EX7-053".into(), "T-FOD".into()];
        g.players[0].trash = vec!["T-DD".into()];
        let mut e = Engine::new(g, &reg);
        // trash hand idx 0 (T-FOD, post-play), gate yes, return pick 0 (the existing trash [DD]).
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-DD".to_string()],
            "the fodder was trashed, the [Dark Dragon] returned to hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-FOD".to_string()],
            "the fodder landed in the trash, the [Dark Dragon] left it"
        );
    }

    // The just-trashed hand card (a [Dark Dragon]) IS a valid return target (post-trash index = 0
    // when the trash was empty). Reverting the "∪ just-trashed" union removes this candidate — which
    // would leave the script's Bool/Indices answers unconsumed (act_scripted fails loudly on that).
    #[test]
    fn on_play_just_trashed_card_is_returnable() {
        let reg = Registry::new(vec![&CARD, &DDMON]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-053".into(), "T-DD".into()]; // only hand card is the [DD] itself
        g.players[0].trash = vec![]; // empty trash → the returnable card is the just-trashed one
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        // Round trip: trashed then immediately returned — the interesting assertion is that
        // `act_scripted` consumed exactly these 3 answers (the union offered the just-trashed card).
        assert_eq!(c.players[0].hand, vec!["T-DD".to_string()]);
        assert!(c.players[0].trash.is_empty());
    }

    // Empty hand → the MANDATORY "trash 1 card in your hand" is skipped, but the "Then, you may
    // return 1 … Digimon from your trash" STILL opens over the EXISTING trash (the trash isn't a "by"
    // cost gating the return). Accepting returns the trash Digimon.
    #[test]
    fn on_play_empty_hand_skips_trash_but_still_offers_return() {
        let reg = Registry::new(vec![&CARD, &DDMON]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-053".into()]; // hand is empty right after the play consumes it
        g.players[0].trash = vec!["T-DD".into()]; // a [Dark Dragon] Digimon already in trash
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-DD".to_string()],
            "no hand card to trash, but the trash Digimon was still returned"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // Inherited ＜Retaliation＞ on the carrier.
    #[test]
    fn inherited_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-053", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
