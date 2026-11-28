//! BT9-040 Angewomon (X Antibody)（エンジェウーモンX抗体） — Yellow Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Archangel]/[X Antibody], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Angewomon]
//!         [When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon
//!           checks 1 fewer security cards) until the end of your opponent's turn. Then, if
//!           [Angewomon] or [X Antibody] is in this Digimon's digivolution cards and you have 5 or
//!           fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!           your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed "Yellow Lv.4 cost 3" + [Special Digivolution Condition] "[Digivolve] 0 from
//!   [Angewomon]" (bare-bracket EXACT name).
//!
//! References: Q1834.

use crate::card_query::catalog::bt9_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_040::GRANT_PICK;

/// Q1834: whether a digivolution card (strictly below the active top) of `me` has a NAME equal to
/// "Angewomon" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count — it must be the
/// card name.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_ANGEWOMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }],
            |ctx, _| recover_after_grant(ctx),
        ));
    }
    recover_after_grant(ctx)
}

fn recover_after_grant(ctx: &Ctx) -> RunResult {
    Ok(
        if ctx
            .self_iid
            .clone()
            .clone()
            .is_some_and(|me| has_named_under_card(ctx, me))
            && ctx.game.security_len(ctx.controller) <= 5
        {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT9-040",
    name: "エンジェウーモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Angewomon] — bare-bracket exact name.
        DigivolveReq {
            cost: 0,
            name_exact: Some("エンジェウーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARCHANGEL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon checks 1 fewer security cards) until the end of your opponent's turn. Then, if [Angewomon] or [X Antibody] is in this Digimon’s digivolution cards and you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【進化時】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。その後、このデジモンの進化元に、「エンジェウーモン」か「X抗体」があるとき、自分のセキュリティが5枚以下なら、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
            "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。之後，此數碼寶貝的進化元中，有「天女獸」或「X抗體」時，若我方安全區有5張卡片以下，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【进化时】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。此后，当此数码宝贝的进化源中存在“天女兽”或“X抗体”时，若我方持有的安防卡牌不多于5张，则《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An "Angewomon" source (off-colour so only the exact-name X-evo line satisfies). After the
    // X-evo, "Angewomon" is a DIGIVOLUTION CARD under the top → the name check passes.
    static ANGEWOMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A non-Angewomon Lv.4 yellow source (the printed line); leaves no named under-card.
    static PLAIN4: CardDef = CardDef {
        number: "T-PLAIN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // X-evo from [Angewomon]: grant ＜Security Attack -1＞ AND (Angewomon under-card + ≤5 security)
    // → Recovery +1.
    #[test]
    fn x_evo_grants_and_recovers_with_named_under_card() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ANGE"])); // off-colour Angewomon → only the X-evo line
        g.players[0].hand = vec!["BT9-040".into()];
        g.players[0].security = vec!["T-FILL".into(); 2]; // ≤5
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw + Recovery
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "granted Sec-Attack -1"
        );
        assert_eq!(c.players[0].security.len(), 3, "Recovery +1 fired (2 → 3)");
    }

    // No named digivolution card (a plain Lv.4 yellow source, printed line): grant only, NO recovery.
    #[test]
    fn no_named_under_card_skips_recovery() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLAIN4"])); // plain Lv.4 yellow → printed line, cost 3
        g.players[0].hand = vec!["BT9-040".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "still grants Sec-Attack -1"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "no named under-card → no Recovery"
        );
    }
}
