//! Each pair of sources explicitly activates the listed DP effect once (§15-15-7-2).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_041::MINUS2000_PICK;
use crate::decision::prompt::catalog::bt12_041::MINUS3000_PICK;

/// `[When Digivolving]`: for every 2 digivolution cards, 1 opp Digimon −3000 DP (the dynamic count).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    repeat_dp_effect(ctx, digivolution_card_count(ctx.game, me) / 2)
}

// Each explicit activation chooses on the board left by the preceding one (§15-15-7-2).
fn repeat_dp_effect(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS3000_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::ModifyDp {
        iid,
        delta: -3000,
        duration: Duration::ThisTurn,
    }];
    if remaining == 1 {
        return Ok(Outcome::Sequence(ops));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        repeat_dp_effect(ctx, remaining - 1)
    }))
}

/// `[Your Turn]` ＜Draw 1＞ when an opponent's Digimon is deleted by dropping to 0 DP, on your turn.
fn your_turn_draw_on_zero(ctx: &Ctx) -> RunResult {
    let fires = ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.cause == Cause::DpZero && m.owner != ctx.controller)
        && ctx.game.turn() == ctx.controller;
    if !fires {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_041::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !carrier_prints_save(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS2000_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-041",
    name: "チョ・ハッカイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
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
                "[When Digivolving] For every 2 cards in this Digimon's digivolution cards, activate the following effect:・1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【進化時】このデジモンの進化元2枚ごとに、以下の効果を発揮する。・このターンの間、相手のデジモン1体をDP-3000。",
                "【進化時】此數碼寶貝每有2張進化元卡，發揮以下的效果。・此回合內，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】此数码宝贝每持有2张进化源，发动1次以下效果。\n·本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an opponent's Digimon is deleted by having 0 DP, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】相手のデジモンのDPが0になって消滅したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】對方的數碼寶貝DP值變成0後消滅時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】当对方数码宝贝的DP变为0被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| your_turn_draw_on_zero(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_IN_TEXT_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ＜Save＞-text Lv.6 carrier (for the inherited box test).
    static SAVE_TOP: CardDef = CardDef {
        number: "T-STOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_save_true_from_its_own_requirement_line() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(4) && r.cost == 3)
        );
    }

    // [When Digivolving]: with 4 digivolution cards after digivolving → 4/2 = 2 reps of -3000.
    #[test]
    fn when_digivolving_minus_3000_per_two_undercards() {
        let reg = Registry::new(vec![&CARD, &SRC4, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // Source already has 3 cards under its top SRC4 (so post-digivolve = 4 digivolution cards).
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "T-UND", "T-UND", "T-S4"]));
        g.players[0].hand = vec!["BT12-041".into()];
        g.players[0].deck = vec!["T-UND".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
        // After digivolve, BT12-041 tops a 5-card stack → 4 digivolution cards → 2×(-3000) = -6000.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            2000,
            "8000 base − 6000 (2 reps)"
        );
    }

    // [Your Turn] ＜Draw 1＞ when an opponent's Digimon drops to 0 DP on your turn.
    #[test]
    fn your_turn_draw_on_opp_zero() {
        // Drive via a -DP effect that drops the opp to 0 (rule-check DpZero) while Cho-Hakkaimon is up.
        static ZAP: CardDef = CardDef {
            number: "T-ZAP",
            name: "Zapmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(10),
                                delta: -8000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ZAP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-041"])); // the [Your Turn] listener (top)
        g.players[0].battle.push(inst(2, &["T-ZAP"])); // the -DP effect
        g.players[0].deck = vec!["T-UND".into(), "T-UND".into()]; // draw fuel
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 8000 DP opp → 0 after -8000
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "opp deleted by 0 DP"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "＜Draw 1＞ fired on the opp 0-DP deletion"
        );
    }

    // inherited [When Attacking]: ＜Save＞-text carrier → 1 opp -2000.
    #[test]
    fn inherited_minus_2000_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-041", "T-STOP"])); // Cho-Hakkaimon buried; Save top
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()]; // a security card so the player attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            6000,
            "8000 − 2000"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_IN_TEXT_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-041".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            crate::effective_dp(c, &reg, 10) < 4000
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
