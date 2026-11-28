//! ST22-10 Amethyst Mandala（金剛界曼荼羅） (金剛界曼荼羅) — Yellow Option, play cost 6, [Onmyōjutsu], SR.
//! Effect: When effects trash this card from the security stack, activate its [Security]
//!         effects.
//!         {Security} [All Turns] When any of your Digimon with [Renamon], [Kyubimon],
//!         [Taomon] or [Sakuyamon] in their names would leave the battle area other than in
//!         battle, by trashing this card, 1 of those Digimon doesn't leave.
//!         [Main] ＜Draw 1＞. Then, place this card face up as the bottom security card.
//! Inherited: (none)
//! Security: [Security] 1 of your opponent's Digimon gets -9000 DP for the turn.
//! ja: このカードがセキュリティから効果で破棄されたとき、このカードの【セキュリティ】効果を発揮する。
//!     {セキュリティ}【お互いのターン】名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」を
//!     含む自分のデジモンがバトル以外でバトルエリアを離れるとき、このカードを破棄することで、その
//!     デジモン1体は離れない。【メイン】≪1ドロー≫。その後、このカードをセキュリティの下に表向きで置く。
//!     【セキュリティ】ターン終了まで、相手のデジモン1体をDP-9000。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_10::DEBUFF_PROMPT;
use crate::decision::prompt::catalog::st22_10::GUARD_GATE;

static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|member| {
                !member.battle
                    && member.facts.as_ref().is_some_and(|facts| {
                        facts.owner == ctx.controller
                            && facts.is_digimon
                            && [
                                &crate::card_query::catalog::st22_10::NAME_CONTAINS_1,
                                &crate::card_query::catalog::st22_10::NAME_CONTAINS_2,
                                &crate::card_query::catalog::st22_10::NAME_CONTAINS_3,
                                &crate::card_query::catalog::st22_10::NAME_CONTAINS_4,
                            ]
                            .iter()
                            .any(|name| facts.matches_name(name))
                    })
            })
            .map(|member| member.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GUARD_GATE),
        payment: CostPlan::One(CostPart::TrashThisSecurity),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

// [Main]: ＜Draw 1＞, then this card face up at the BOTTOM of the security stack.
fn main_draw_then_bottom(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisCardFaceUpOnSecurityBottom,
    ]))
}

// [Security]: 1 opponent Digimon gets -9000 DP for the turn.
fn security_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -9000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST22-10",
    name: "金剛界曼荼羅",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::ONMY_JUTSU],
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gets -9000 DP for the turn.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体をDP-9000。",
                "【安全區】效果。\n【安全區】在回合結束前，對方1隻數碼寶貝的DP值-9000。",
                "【安防】直到回合结束为止，对方1只数码宝贝的DP-9000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 1＞. Then, place this card face up as the bottom security card.",
                "【メイン】≪1ドロー≫。その後、このカードをセキュリティの下に表向きで置く。",
                "【主要】《1抽》。之後，將這張卡片正面朝上放置在安全區下面。",
                "【主要】《抽1张卡》。此后，将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [All Turns]",
                "{セキュリティ}【お互いのターン】",
                "｛安全區｝【雙方回合】",
                "{安防}【双方的回合】",
            )),
            text: PromptText::new(
                "{Security} [All Turns] When any of your Digimon with [Renamon], [Kyubimon], [Taomon] or [Sakuyamon] in their names would leave the battle area other than in battle, by trashing this card, 1 of those Digimon doesn't leave.",
                "{セキュリティ}【お互いのターン】名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」を含む自分のデジモンがバトル以外でバトルエリアを離れるとき、このカードを破棄することで、そのデジモン1体は離れない。",
                "｛安全區｝【雙方回合】我方名稱包含「妖狐獸」/「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝因對戰以外的原因離開戰鬥區時，廢除這張卡片，其中1隻數碼寶貝即不會離開。",
                "{安防}【双方的回合】当我方名称中包含“狐狸兽”/“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝因战斗以外的方式将要离开战斗区时，可丢弃此卡牌，并使其中的1只数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_then_bottom(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Sakuyamon]-named own Digimon — the guard's protectee.
    static SAKU: CardDef = CardDef {
        number: "T-SAKU",
        name: "Test サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A non-named own Digimon — must NOT be protected.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The opponent's effect deleter (an effect leave: `battle = false`). DP 12000 keeps it
    // alive through the chained -9000 (§17 would eat a smaller body).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(8),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(6),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SAKU, &PLAIN, &DEL, &FILLER])
    }

    // [Main]: draw 1, then the used card itself lands FACE UP as the BOTTOM security card
    // (index 0) — the §9-1-5 trash is suppressed.
    #[test]
    fn main_draws_then_places_self_faceup_at_security_bottom() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].hand = vec!["ST22-10".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].battle.push(inst(1, &["T-SAKU"])); // the §4-22 yellow source
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "use cost 6 paid (8 → 2)");
        assert_eq!(c.players[0].hand, vec!["T-FILL".to_string()], "＜Draw 1＞");
        assert!(
            c.players[0].trash.is_empty(),
            "the §9-1-5 trash is suppressed"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(bottom.card, "ST22-10", "the BOTTOM security card (index 0)");
        assert!(bottom.faceup, "placed face UP");
    }

    // The full N9 chain: an opponent EFFECT deletion of the named Digimon (battle = false)
    // offers the face-up guard; paying ("by trashing this card") prevents the leave AND the
    // effect-trash chains this card's own [Security] -9000.
    #[test]
    fn guard_prevents_effect_leave_and_chains_its_security_debuff() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.players[0].battle.push(inst(6, &["T-SAKU"]));
        g.players[0].security = vec![SecCard::up("ST22-10".into())];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 20 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("guard gate");
        assert_eq!(d.chooser, 0, "the guard's owner answers");
        assert_eq!(d.prompt.label.as_ref(), Some(GUARD_GATE.text()));
        // Paying the cost trashes this card from security → its [Security] chains: the
        // -9000 pick over the opponent's (= p1's) Digimon.
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("chained [Security] pick");
        assert_eq!(d.chooser, 0);
        assert_eq!(d.prompt.label.as_ref(), Some(DEBUFF_PROMPT.text()));
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 6),
            "the named Digimon didn't leave"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the guard paid itself away"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "ST22-10"));
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            3000,
            "the chained [Security]: 12000 - 9000 for the turn"
        );
    }

    // "Other than in battle": a battle loss never offers the guard — the Digimon leaves and
    // the face-up guard stays put.
    #[test]
    fn battle_deletion_does_not_offer_the_guard() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        let mut saku = inst(6, &["T-SAKU"]);
        saku.suspended = true; // a legal attack target
        g.players[0].battle.push(saku);
        g.players[0].security = vec![SecCard::up("ST22-10".into())];
        g.players[1].battle.push(inst(20, &["T-DEL"])); // 12000 beats 10000 in battle
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(6),
            }),
            StepResult::Idle,
            "no gate — a battle deletion is out of the guard's scope"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 6),
            "the battle loss went through"
        );
        assert_eq!(c.players[0].security.len(), 1, "the guard stays");
    }

    // The name gate: an effect leave of a NON-named Digimon never offers the guard.
    #[test]
    fn non_named_digimon_is_not_protected() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.players[0].battle.push(inst(6, &["T-PLAIN"]));
        g.players[0].security = vec![SecCard::up("ST22-10".into())];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 6),
            "no name match → no prevent"
        );
        assert_eq!(c.players[0].security.len(), 1);
    }

    // Declining the optional by-cost lets the leave happen and keeps the guard in security.
    #[test]
    fn declining_the_guard_lets_the_leave_happen() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.players[0].battle.push(inst(6, &["T-SAKU"]));
        g.players[0].security = vec![SecCard::up("ST22-10".into())];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 20 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 6), "deleted");
        assert_eq!(c.players[0].security.len(), 1, "the guard was not paid");
        assert!(c.players[0].trash.iter().all(|x| x != "ST22-10"));
    }

    // [Security] via the §13 security check: -9000 for the turn on 1 opponent Digimon (the
    // attacker), with NO effect-trash double-fire of the head flag.
    #[test]
    fn security_check_debuffs_an_opponent_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.players[0].security = vec![SecCard::down("ST22-10".into())];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("debuff pick");
        assert_eq!(d.chooser, 0);
        assert_eq!(d.prompt.label.as_ref(), Some(DEBUFF_PROMPT.text()));
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 3000, "12000 - 9000");
        assert!(c.players[0].security.is_empty());
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST22-10"),
            "the checked card went to the trash ONCE (§13 — not an effect trash)"
        );
    }
}
