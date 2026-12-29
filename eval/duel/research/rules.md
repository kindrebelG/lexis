# Dependency rules between roles, ranked by cross-school agreement

Role words and their sources are in `roles.tsv`; a row's URL describes the school or convention, but the role assigned to the word is often my judgement. Feature/module directory names carry no role. "X uses Y" = a file in role X uses a name declared in a file in role Y. Quotes are verbatim from the source; **Inf.** marks my inference. Schools: H hexagonal, C clean, O onion, D DDD layered.

**Before any rule fires (Inf.):** assign a role only from layer-like evidence (deepest recognised directory first, then suffix/prefix); require the repo to show at least two distinct safe role directories before enforcing; skip ambiguous names resolved by more than one declaring file; exempt tests, migrations and generated code.

| # | Rule | Agreement |
|---|---|---|
|1|domain must not use driven-adapter|H C O D + .NET, Go DDD|
|2|domain/application must not use driving-adapter or presentation|H C O D|
|3|domain must not use application|C O D (H does not split the inside)|
|4|application must not use a concrete driven-adapter|H C O; D-layered and Microsoft's microservice guide allow it|
|5|only wiring names concrete adapters|H C O, DI|
|6|adapters must not use other adapters (driving must not use driven)|H-tooling, O-tooling; weaker in prose|
|7|shared-kernel must not use features or outer roles|D, front-end guides|
|8|production must not use test-support|Inf. (universal practice)|
|9|slices/contexts must not use each other's internals|vertical slice, FSD, D|

**1. Domain must not use driven adapters, because** business rules must survive a change of technology. C: "source code dependencies can only point inwards." O: "all code can depend on layers more central, but code cannot depend on layers further out from the core." D: "eliminate any dependency on infrastructure, user interface, or even application logic that is not business logic." [Martin, Palermo, Evans]
*Check:* use link from `domain/` (or entities, aggregates) into persistence, infrastructure, adapter/out, or a technology-prefixed name.
*False alarms:* Active Record (Rails, Laravel Eloquent, Django): the model *is* the persistence object, so `models/` using the ORM is by design. JPA/TypeORM annotations on entities are pragmatic coupling. A logger or clock declared in infrastructure.

**2. The inside must not use driving adapters or presentation, because** the application must be drivable by a user, test or script alike. H: "code pertaining to the inside part should not leak into the outside part." [Cockburn] D: each layer "depends only on the layers below." [Evans]
*Check:* domain/application file using a name from controllers, web, views, presenters, components.
*False alarms:* Clean's presenter is called through an output port, so only the *interface* (inside) may be named. Request/response DTOs declared in `web/` but consumed by a use case are a real violation in C and O, yet very common; report at lower severity. Laravel/Rails jobs hold logic and are both entry point and use case. Front ends: a store or hook using a toast/router component.

**3. Domain must not use application, because** use cases orchestrate entities, not the reverse. C: entities are inside use cases; ArchUnit's onion rule lets domain layers be accessed by outer ones only. [Martin, ArchUnit]
*Check:* `domain/` → `application/`, `usecases/`, `*UseCase`, `*Handler` under application.
*False alarms:* a repository or domain-event interface misfiled under `application/`; projects whose `core/` or "Application Core" holds both (Microsoft) - treat as one role.

**4. Application must not use concrete driven adapters; it uses ports, because** the implementation must be swappable, including for test doubles. O: "Only the interface is in the application core." MS: "infrastructure and implementation details depend on the Application Core." H: driven ports are owned by the app. [Palermo, MS, Cockburn talk]
*Check:* `application/` → `infrastructure/`, `adapters/out`, `Sql*`/`Jpa*`/`Http*` implementations. A port file using an adapter is the same breach.
*False alarms:* **Schools genuinely disagree.** Microsoft's DDD microservice guide: "the Application layer depends on Domain and Infrastructure." Classic layering puts infrastructure below application. Rails, Django, plain Spring (service → `JpaRepository` interface) never intended ports. Enforce only where port declarations exist. **Inf.**

**5. Only wiring names concrete adapters, because** choosing implementations is a separate job. "A DI Container should only be referenced from the Composition Root." [Seemann] MS: in the UI layer "No direct instantiation of or static calls to the Infrastructure layer types should be allowed", while the startup file may reference them. [MS] Cockburn's configurator does the same. [Cockburn talk]
*Check:* count files using each adapter implementation; users should be wiring, tests, or the adapter's own directory.
*False alarms:* by definition `main`, `Program.cs`, `Startup`, providers, `*Module`, route tables, settings use everything: they are exempt as users. Annotation-scanned DI leaves no link at all. Barrel/index files re-export.

**6. Adapters must not use other adapters, above all driving → driven, because** that bypasses the application. ArchUnit marks each adapter `mayNotBeAccessedByAnyLayer()`. [ArchUnit] "[Adapters] are not supposed to be called directly in any point in code, only through ports." [DDH] MS says UI and Infrastructure both depend on the core "but not on one another (necessarily)". [MS]
*Check:* controllers/web → persistence/adapter/out; one named adapter directory → another.
*False alarms:* CRUD apps, Spring controller → repository, CQRS read side querying the database directly (**Inf.**), shared mapping/DTO helpers within infrastructure, decorators wrapping another adapter.

**7. Shared kernel must not depend on features, contexts or adapters, because** everything depends on it. D: "Keep this kernel small." [Evans] Components "depend on the Shared Kernel but ... [are] decoupled from each other." [Graça] bulletproof: "shared -> features -> app". [BP]
*Check:* `shared/`, `common/`, `seedwork/` → any feature, context or adapter directory.
*False alarms:* `common/` used as a dumping ground inside one app; take the parent directory's role when nested.

**8. Production code must not use test-support, because** it would ship test doubles. **Inf.**; O only says tests sit at the outer edge. [Palermo]
*False alarms:* in-memory adapters used for development, seeders using factories, `testing/` as a published library, Storybook.

**9. A slice or bounded context must not reach into a sibling's internals, because** "Minimize coupling between slices, and maximize coupling in a slice." [Bogard] FSD: a module may import other slices only "located on layers strictly below". [FSD] "It might not be a good idea to import across the features." [BP]
*Check:* under `features/`, `modules/`, `contexts/`, `slices/`, `apps/`: a link from `X/...` to `Y/...` that does not target Y's public surface (index, contracts, api, events).
*False alarms:* Django and Rails apps relate models across apps; FSD exempts `app` and `shared`, whose segments import freely; a modular monolith's published contracts.

## Legitimate cross-cutting allowances
- **DTO sharing:** Clean passes plain data across boundaries and no entities or database rows passed inward; an outer file using an inner DTO is always fine. [Martin]
- **Implementing counts as using:** adapter → port, adapter → domain are correct, inward links.
- **Front ends:** `components → hooks/store → api` is normal; `api/` there is *outbound*. Apply only rules 7-9 unless real domain/adapters directories exist. **Inf.**
- **Flat feature packages** (Spring Boot's `customer/CustomerController, CustomerService, CustomerRepository` [SPB]): suffix roles are weak evidence; advise, never fail.
- **Ambiguity flips:** `ports/` = HTTP handlers in Three Dots' Go layout [TD]; Django `views` handle requests [DJ]; `adapters/` may be both sides.

## Sources
Martin https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html · Palermo https://jeffreypalermo.com/2008/07/the-onion-architecture-part-1/ · Evans https://domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf · Cockburn https://alistair.cockburn.us/hexagonal-architecture/ · Cockburn talk https://alistaircockburn.com/Talk%202025-11%20Hexagonal.pdf · MS https://learn.microsoft.com/en-us/dotnet/architecture/modern-web-apps-azure/common-web-application-architectures · MS microservice guide https://learn.microsoft.com/en-us/dotnet/architecture/microservices/microservice-ddd-cqrs-patterns/ddd-oriented-microservice · Seemann https://blog.ploeh.dk/2011/07/28/CompositionRoot/ · ArchUnit https://github.com/TNG/ArchUnit/blob/main/archunit/src/main/java/com/tngtech/archunit/library/Architectures.java · DDH https://github.com/Sairyss/domain-driven-hexagon · Graça https://herbertograca.com/2017/11/16/explicit-architecture-01-ddd-hexagonal-onion-clean-cqrs-how-i-put-it-all-together/ · BP https://github.com/alan2207/bulletproof-react/blob/master/docs/project-structure.md · Bogard https://www.jimmybogard.com/vertical-slice-architecture/ · FSD https://feature-sliced.design/docs/reference/layers · SPB https://docs.spring.io/spring-boot/reference/using/structuring-your-code.html · TD https://threedots.tech/post/ddd-cqrs-clean-architecture-combined/ · DJ https://docs.djangoproject.com/en/5.2/intro/reusable-apps/
