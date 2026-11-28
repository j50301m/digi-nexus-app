//! EX7-020 Paledramon（ペイルドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Data, [Dragon].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.
//!     Then, if your opponent has no Digimon with digivolution cards, this Digimon gains ＜Jamming＞
//!     and ＜Blocker＞ until the end of your opponent's turn.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's
//!     Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_020::TRASH_BOTTOM_PICK;
use crate::decision::prompt::catalog::ex7_020::TRASH_TOP_PICK;

/// `[When Digivolving]`: trash the bottom 2 dv cards of 1 opponent Digimon; then if the opponent
/// has no dv-card Digimon (post-trash), THIS Digimon gains ＜Jamming＞+＜Blocker＞ until their turn end.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "Trash the bottom 2 …" — Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    // Mandatory pick when a legal target exists (no "you may"); no target ⇒ the trash half is skipped
    // but the "Then" grant still evaluates (the opponent may already have no dv-card Digimon).
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &TRASH_BOTTOM_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(2),
        });
    }
    if ops.is_empty() {
        return then_grant_if_opponent_is_bare(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_grant_if_opponent_is_bare(ctx, me)
    }))
}

/// "Then, if your opponent has no Digimon with digivolution cards, this Digimon gains ＜Jamming＞ and
/// ＜Blocker＞ until the end of their turn." — the test is taken on the board AFTER the trash
/// (§15-8-3-7), so a stack the trash really emptied counts and a blocked trash keeps its cards.
fn then_grant_if_opponent_is_bare(ctx: &Ctx, me: Iid) -> RunResult {
    let opp_still_has_dv = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| digivolution_card_count(ctx.game, iid) > 0);
    if opp_still_has_dv {
        return Ok(Outcome::Nothing);
    }
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Jamming,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: dur,
        },
    ]))
}

/// Inherited `[When Attacking][OPT]`: trash the top digivolution card of 1 opponent Digimon
/// (mandatory when a target exists). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn inherited_trash_top(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TOP_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-020",
    name: "ペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGON],
    rule_traits: &["氷雪型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体の進化元を上から1枚破棄する。",
                "【攻擊時】［每回合1次］從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, this Digimon gains ＜Jamming＞ and ＜Blocker＞ until the end of your opponent's turn.",
                "【進化時】相手のデジモン1体の進化元を下から2枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、相手のターン終了まで、このデジモンは≪ジャミング≫と≪ブロッカー≫を得る。",
                "【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，若場上不存在對方持有進化元的數碼寶貝，在對方回合結束前，此數碼寶貝獲得《干擾》和《格擋》。",
                "【进化时】丢弃对方1只数码宝贝最下方的2张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则直到对方的回合结束为止，此数码宝贝获得《干扰》和《阻挡者》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_trash_top(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    /// Digivolve p0's Lv.3 (iid 1) into Paledramon, with one opponent Digimon (iid 10) carrying
    /// `opponent_stack`. `script` answers the `[When Digivolving]` box.
    fn digivolve_into_paledramon(opponent_stack: &[&str], script: &[Answer]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &BASE3, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["EX7-020".into()];
        g.players[0].deck = vec!["T-U".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, opponent_stack));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        (e.committed().clone(), reg)
    }

    // [When Digivolving]: trash the bottom 2 dv cards; the target had exactly 2 (post-trash 0) and
    // is the only opponent Digimon → self gains ＜Jamming＞+＜Blocker＞.
    #[test]
    fn trashes_bottom_2_then_grants_when_opp_has_none() {
        let (c, reg) =
            digivolve_into_paledramon(&["T-U", "T-U", "T-OPP"], &[Answer::Iids(vec![10])]);
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon is still there");
        assert_eq!(victim.stack(), vec!["T-OPP".to_string()]);
        assert!(crate::has_keyword(&c, &reg, 1, Property::Jamming));
        assert!(crate::has_keyword(&c, &reg, 1, Property::Blocker));
    }

    // The target keeps ≥1 dv card after the trash → NO keyword grant.
    #[test]
    fn no_grant_when_dv_cards_remain() {
        let (c, reg) = digivolve_into_paledramon(
            &["T-U", "T-U", "T-U", "T-OPP"], // 3 dv cards → 1 survives
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("still there")
                .stack()
                .len(),
            2
        );
        assert!(!crate::has_keyword(&c, &reg, 1, Property::Jamming));
        assert!(!crate::has_keyword(&c, &reg, 1, Property::Blocker));
    }

    // The INHERITED `[When Attacking][OPT]` box: while Paledramon is a digivolution card, its
    // carrier's attack trashes the TOP digivolution card of a chosen opponent Digimon.
    #[test]
    fn inherited_when_attacking_trashes_the_top_dv_card() {
        let reg = Registry::new(vec![&CARD, &BASE3, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-020", "T-OPP"])); // carrier on top
        g.players[1].battle.push(inst(10, &["T-U", "T-U", "T-OPP"]));
        g.players[1].security = vec!["T-U".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon is still there");
        assert_eq!(
            victim.stack(),
            vec!["T-U".to_string(), "T-OPP".to_string()],
            "the TOP digivolution card (the one directly under the top card) was trashed"
        );
    }
}
