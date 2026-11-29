```
src/
  modules/
    booking/
      domain/        booking.ts (entity, invariants), money.ts (value object)
      application/   create-booking.ts (use case), ports.ts (BookingRepo, PaymentGateway interfaces)
      infrastructure/ drizzle-booking-repo.ts, stripe-gateway.ts
      index.ts       export { createBooking } ; export type { Booking }
    catalog/ …
  app/               Next.js routes — thin, call modules/*/index.ts
  lib/               truly shared, domain-agnostic utilities
```
ESLint sketch:
```js
"no-restricted-imports": ["error", { patterns: [{ group: ["@/modules/*/*"], message: "Import modules via their index.ts" }] }]
```
