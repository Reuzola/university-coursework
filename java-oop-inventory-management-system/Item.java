public abstract class Item implements Service{

   protected String itemName;
   protected double itemPrice;
   protected int itemQuantity;
   protected Provider provider;
   protected String type; // "physical" or "digital"

   public Item(String itemName, double itemPrice, int itemQuantity, Provider provider, String type) {
      this.itemName = itemName;
      this.itemPrice = itemPrice;
      this.itemQuantity = itemQuantity;
      this.provider = provider;
      this.type = type;
   }

   // Getters and setters
   public String getItemName() {
      return itemName;
   }
   public void setItemName(String itemName) {
      this.itemName = itemName;
   }
   public double getItemPrice() {
      return itemPrice;
   }
   public void setItemPrice(double itemPrice) {
      this.itemPrice = itemPrice;
   }
   public int getItemQuantity() {
      return itemQuantity;
   }
   public void setItemQuantity(int itemQuantity) {
      this.itemQuantity = itemQuantity;
   }
   public Provider getProvider() {
      return provider;
   }
   public void setProvider(Provider provider) {
      this.provider = provider;
   }
   public String getType() {
      return type;
   }
   public void setType(String type) {
      this.type = type;
   }

   // Public methods
   public abstract void updateQuantity(int purchasedQuantity);

   public abstract double calculateVolumetricWeight();

   public abstract double calculateShippingFee();

   public abstract double calculateTotalWorth();

   @Override
   public String displayServiceInfo(){
      return ("Item: " + itemName + "\n" +
               "Price: $" + itemPrice + "\n" +
               "Quantity: " + itemQuantity + "\n" +
               "Provider: " + provider.getName() + "\n" +
               "Provider Contact: +" + provider.getCountryCode() + "(" + provider.getAreaCode() + ")" + provider.getPhoneNumber());
   }
}
