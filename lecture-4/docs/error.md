# Error

mobility.public> alter table tickets
                 add column product_id text
                     references products(code) NOT NULL
[23502] ERROR: column "product_id" of relation "tickets" contains null values

## Breaking changes

```sql
select t.id, t.product_code
from tickets t
    left join products p on p.code = t.product_code
where t.product_code is null or p.code is null;
```

The above query no longer works:

[42703] ERROR: column t.product_code does not exist
  Position: 81

## Why is it unsafe?

### How would existing tickets get their new product_id?

Existing tickets should get their new product_id by querying the products table.

### What happens to code that still expects product_code?

It breaks, because the product_code column no longer exists.
