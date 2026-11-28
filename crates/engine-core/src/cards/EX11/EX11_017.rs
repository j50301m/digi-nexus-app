//! EX11-017 Skadimon（スカーディモン） — Digimon / Blue·Yellow / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Ice-Snow] trait: Cost 3.
//! [Effect]
//!   ＜Iceclad＞ ＜Barrier＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 [Suzune Kazuki] or
//!     level 4 or lower [Ice-Snow] trait Digimon card from your hand without paying the cost.
//!   [All Turns] [Once Per Turn] When other Digimon are played or digivolve, trash any 3 digivolution
//!     cards from your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't
//!     suspend until their turn ends.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! (no official Q&A for this card)
//!
//! - digivolve: §4-24 printed Blue/Yellow Lv.5 = two single-colour OR lines (cost 4); the SDC "Lv.5
//!   w/[Ice-Snow] trait: Cost 3" = a trait-scoped line, no colour gate (ST24-02 idiom).
//!
//! References: §16-25.

use crate::card_query::catalog::ex11_017 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_017::LOCK_PICK;
use crate::decision::prompt::catalog::ex11_017::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_017::TRASH3;

/// "[Suzune Kazuki] OR a level 4 or lower [Ice-Snow]-trait Digimon" — the [OPT] play predicate.
fn suzune_or_le4_ice_snow(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
        || (d.printed_card_type() == CardType::Digimon
            && d.printed_level().matches(|lv| lv <= 4)
            && crate::card_query::catalog::ex11_017::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play][When Digivolving][When Attacking][OPT]`: you may play 1 [Suzune Kazuki] or a level 4 or
/// lower [Ice-Snow] Digimon from your hand for free.
fn play_suzune_or_ice(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], suzune_or_le4_ice_snow, &PLAY_GATE)
}

/// `[All Turns][OPT]` (`When::AnyPlayedOrAnyDigivolved`): when OTHER Digimon (either player) are
/// played or digivolve, trash any 3 dv cards under the opponent's Digimon, then 1 opponent Digimon
/// with NO dv cards can't suspend until their turn ends.
fn other_played_or_digivolved(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "OTHER Digimon" — the just-played/digivolved subject must NOT be this Skadimon.
    let another = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx.event.digimon_plays().any(|play| play.iid != me),
        Event::Digivolved { iid, .. } => iid != me,
        _ => false,
    };
    if !another {
        return Ok(Outcome::Nothing);
    }
    let ops = trash_any_n_dv_under_opponent(ctx, 3, &TRASH3)?;
    if ops.is_empty() {
        // Nothing trashed: the lock is judged on the board as it stands.
        return then_lock_a_bare_one(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_lock_a_bare_one(ctx)
    }))
}

/// "Then, 1 of their Digimon with no digivolution cards can't suspend until the end of their turn."
/// — the pool is read on the POST-trash board (§15-8-3-7): a Digimon step 1 really emptied
/// qualifies, one whose trash was blocked keeps its cards and does not.
fn then_lock_a_bare_one(ctx: &Ctx) -> RunResult {
    let no_dv_targets = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if no_dv_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(no_dv_targets, 1, 1, &LOCK_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::Restrict {
                iid: target.clone(),
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX11-017",
    name: "スカーディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Ice-Snow] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Iceclad, Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 [Suzune Kazuki] or level 4 or lower [Ice-Snow] trait Digimon card from your hand without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札から、「輝月涼音」か特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，1張「輝月涼音」或擁有「冰雪型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张“辉月凉音”或1张拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are played or digivolve, trash any 3 digivolution cards from your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't suspend until their turn ends.",
                "【お互いのターン】[ターンに1回]他のデジモンが登場/進化したとき、相手のデジモンの進化元を選んで3枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はレストできない。",
                "【雙方回合】［每回合1次］其他數碼寶貝登場/進化時，選擇並廢除3張對方數碼寶貝的進化元卡。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法休息。",
                "【双方的回合】[每回合1次]当其它的数码宝贝登场/进化时，选择并丢弃对方数码宝贝的3张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_suzune_or_ice(ctx),
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| other_played_or_digivolved(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static SUZUNE: CardDef = CardDef {
        number: "T-SUZ",
        name: "輝月涼音",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ICE4: CardDef = CardDef {
        number: "T-ICE4",
        name: "Ice4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static ICE5: CardDef = CardDef {
        number: "T-ICE5",
        name: "Ice5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5), // > 4 → NOT a legal free-play target
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A plain Blue Lv.5 source (no [Ice-Snow]) — exactly ONE cost line qualifies, so the engine
    // raises no cost-line `ChooseMode` before the card's own effects.
    static SRC5_PLAIN: CardDef = CardDef {
        number: "T-S5P",
        name: "Src5plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Predicate: [Suzune Kazuki] and a Lv.4 [Ice-Snow] Digimon match; a Lv.5 [Ice-Snow] Digimon does not.
    #[test]
    fn play_predicate() {
        assert!(suzune_or_le4_ice_snow(LiveCard::loose(&SUZUNE)));
        assert!(suzune_or_le4_ice_snow(LiveCard::loose(&ICE4)));
        assert!(
            !suzune_or_le4_ice_snow(LiveCard::loose(&ICE5)),
            "level 5 > 4 → not eligible"
        );
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &SRC5_PLAIN,
            &SUZUNE,
            &ICE4,
            &ICE5,
            &UNDER,
            &OPP,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // effect[0] [When Attacking][OPT]: the [Suzune Kazuki] in hand reaches the board for free.
    // A Tamer on purpose — playing a DIGIMON would itself trip effect[1] (Q: "other Digimon").
    #[test]
    fn plays_suzune_for_free() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5", "EX11-017"]));
        g.players[0].hand = vec!["T-SUZ".into()];
        let mut victim = inst(10, &["T-OPP"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUZ")),
            "[Suzune Kazuki] entered play"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 6, "played without paying its cost 3");
    }

    // effect[1] [All Turns][OPT]: another Digimon being played strips 3 digivolution cards off the
    // opponent's Digimon and locks the now-bare one out of suspending.
    #[test]
    fn other_play_trashes_then_locks() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5", "EX11-017"]));
        g.players[0].hand = vec!["T-OPP".into()]; // the OTHER Digimon being played
        // 3 digivolution cards → trashing all 3 leaves it at 0 (a lock target).
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1, 2]), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon");
        assert_eq!(
            foe.stack(),
            vec!["T-OPP".to_string()],
            "all 3 digivolution cards were trashed"
        );
        assert!(
            foe.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend)),
            "the now-bare Digimon can't suspend"
        );
        assert_eq!(c.players[1].trash.len(), 3);
    }

    // effect[1] is "when OTHER Digimon …": Skadimon digivolving is itself the subject, so the box
    // must stay silent (nothing is trashed, nothing is asked).
    #[test]
    fn ignores_self_as_subject() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5P"]));
        g.players[0].hand = vec!["EX11-017".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 digivolve draw
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // effect[0] also fires here ([When Digivolving]) but the hand holds no eligible card, so it
        // asks nothing either.
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon");
        assert_eq!(foe.stack().len(), 4, "untouched");
        assert!(foe.buffs().is_empty());
    }
}
